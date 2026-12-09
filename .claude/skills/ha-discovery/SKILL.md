---
name: ha-discovery
description: Check that zigbee2mqtt-rs's Home Assistant MQTT discovery is identical to zigbee2mqtt's by running zigbee2mqtt's own homeassistant extension on the same devices and groups, and regenerate the group discovery fixture (crates/api/src/homeassistant/fixtures/groups_zigbee2mqtt.json). Use this whenever the test groups_match_zigbee2mqtt fails, the fixture needs regenerating, Home Assistant discovery code (crates/api/src/homeassistant/) or device exposes change, or the user asks whether discovery configs, entity ids or unique ids match zigbee2mqtt, even if they don't say "fixture" or "harness".
---

# Compare Home Assistant discovery with zigbee2mqtt

zigbee2mqtt-rs publishes the same Home Assistant discovery configs as zigbee2mqtt 2.14.3, byte
for byte. Existing Home Assistant installations rely on this: entity ids, unique ids and device
identifiers must not change when switching. Do not trust a reading of the TypeScript for this.
Run zigbee2mqtt's own extension on the same input and compare.

The scripts in `scripts/` load zigbee2mqtt's `dist/extension/homeassistant.js` and stub what it
imports (settings, logger, MQTT, the zigbee layer and herdsman entities). The extension gets the
devices' exposes, endpoints and groups exactly as zigbee2mqtt-rs sees them, and the scripts record
what it publishes.

Get the extension first. This fetches the zigbee2mqtt package once (`npm pack`, no dependencies):

```sh
HA_JS="$(.claude/skills/ha-discovery/scripts/z2m-setup.sh)"
```

## Groups: the fixture of `groups_match_zigbee2mqtt`

The test in `crates/api/src/homeassistant/tests.rs` runs on every `cargo test --workspace`. It discovers a
fixed set of devices and groups:
* two lights with different color support;
* two endpoints of a multi gang switch;
* a cover;
* an empty group;
* a group mixing a light and a cover.

It then compares every `homeassistant/` message, byte for byte as published, with zigbee2mqtt's
`stringify` (keys sorted) of its entry in
`crates/api/src/homeassistant/fixtures/groups_zigbee2mqtt.json`. That fixture is zigbee2mqtt's output for
the same input. The scripts serialize with zigbee2mqtt's own `dist/util/stringify.js`.

Regenerate the fixture whenever the input changes legitimately, i.e. the test's devices or groups,
or the definitions or exposes of those devices:

```sh
# 1. dump the test's devices (exposes, endpoints) and groups; the dump is written before the
#    comparison, so this works even while the test fails
Z2M_HA_GROUP_DUMP=/tmp/group-input.json cargo test -p zigbee2mqtt-rs-api --lib groups_match_zigbee2mqtt

# 2. run zigbee2mqtt's extension on it, writing the fixture
node .claude/skills/ha-discovery/scripts/groups.js "$HA_JS" /tmp/group-input.json \
    crates/api/src/homeassistant/fixtures/groups_zigbee2mqtt.json

# 3. the test must pass now
cargo test -p zigbee2mqtt-rs-api --lib groups_match_zigbee2mqtt
```

Never regenerate the fixture to make a failing test pass after a change to the discovery code
itself. In that case the failure is the finding: the Rust code now differs from zigbee2mqtt.
Fix the code.

Read `git diff` of the fixture after regenerating it. Only the messages of the changed devices
should differ.

## Devices: every bundled definition

`dump_discovery_for_comparison` (ignored, its output is several MB) discovers one device of every
bundled definition. It writes their exposes and discovery messages:

```sh
Z2M_HA_DUMP=/tmp/ours.json cargo test -p zigbee2mqtt-rs-api --lib dump_discovery_for_comparison -- --ignored
node .claude/skills/ha-discovery/scripts/devices.js "$HA_JS" /tmp/ours.json /tmp/z2m.json
python3 .claude/skills/ha-discovery/scripts/compare.py /tmp/ours.json /tmp/z2m.json | tail -1
```

The last line must read `<n> common topics, 0 differ` with a large `n` (over 20,000 for the
current registry). A count of 0 means the dump came out empty, so the comparison checked nothing.
Above the summary, the script lists the topics only one side has and every differing key.

Run the comparison again with other settings, passing them to both sides:
* Rust side: `Z2M_HA_DUMP_CONFIG='<configuration.yaml>'`;
* node side: `Z2M_SETTINGS='<json merged into the settings>'`.

For example `homeassistant: {legacy_action_sensor: true, experimental_event_entities: true}`.

`compare.py` compares parsed JSON. It doesn't see key order or number formatting; the group
fixture test does.

## When a harness lags behind

The stubs model what this version of the extension reads: `utils` helpers, `Device` / `Group`
fields and `zigbee` iterators. A newer zigbee2mqtt may read more and fail with a `TypeError` in
the harness. In that case extend the stub to match zigbee2mqtt's real implementation in
`dist/model/` or `dist/util/utils.js` of the same package. Don't change the extension.
