---
name: bridge-snapshots
description: Check that zigbee2mqtt-rs's bridge/info, bridge/devices, bridge/groups and bridge/definitions are identical to zigbee2mqtt's by running zigbee2mqtt's own bridge extension (with real zigbee-herdsman and zigbee-herdsman-converters) on the same configuration.yaml and database.db, and regenerate the fixtures in crates/api/src/bridge/fixtures/. Use this whenever the test bridge_snapshots_match_zigbee2mqtt fails, its fixtures need regenerating, the code that renders these payloads (crates/api/src/bridge/snapshots.rs, crates/app/src/config/info.rs, definition payloads, custom clusters) changes, or the user asks whether the bridge payloads, the frontend's device list or definitions match zigbee2mqtt, even if they don't say "snapshot" or "fixture".
---

# Compare the bridge snapshots with zigbee2mqtt

zigbee2mqtt-rs publishes the same `bridge/info`, `bridge/devices`, `bridge/groups` and
`bridge/definitions` as zigbee2mqtt 2.14.3, byte for byte. The frontend and users' scripts
read them. Don't trust a reading of the TypeScript for this: run zigbee2mqtt's own extension on
the same input and compare.

The test `bridge_snapshots_match_zigbee2mqtt` (`crates/api/src/bridge/snapshot_tests.rs`) runs on
every `cargo test --workspace`. It builds a bridge from a fixed `configuration.yaml` and `database.db`
(a coordinator, a Lumi plug with binds and reportings, a disabled switch, a SONOFF sensor with a
custom cluster, an unsupported device, a device still interviewing, three groups), publishes
the four payloads through the bus, and compares each, as published, with `stringify` of its
fixture in `crates/api/src/bridge/fixtures/`.

`scripts/snapshots.js` makes the fixtures. It loads zigbee2mqtt's real settings, `Zigbee`, models,
bridge and onEvent extensions, with real zigbee-herdsman models and ZCL tables and real
zigbee-herdsman-converters definitions. Only the logger, MQTT and herdsman's `Controller` are
stubbed (no adapter: it loads `database.db` into herdsman's models). The values that are ours
(OS, versions, coordinator firmware, network) come from our `bridge/info`. herdsman's cluster
table in `bridge/definitions` is replaced by the SHA-256 of its `stringify` on both sides.

## Setup

This fetches the zigbee2mqtt package and the packages its bridge extension loads, once, into
`~/.cache/zigbee2mqtt-rs/` (no install scripts):

```sh
{ read -r Z2M; read -r NODE_PATH; } < <(.claude/skills/bridge-snapshots/scripts/z2m-setup.sh)
export NODE_PATH
```

## Regenerate and compare

```sh
DUMP=<scratch dir>/bridge-dump
# 1. dump the test's input (configuration.yaml, database.db, our info.json) and our payloads
#    (ours_<name>.json); written before the comparison, so this works while the test fails
Z2M_BRIDGE_DUMP=$DUMP cargo test -p zigbee2mqtt-rs-api --lib bridge_snapshots

# 2. run zigbee2mqtt's bridge on that input, writing the fixtures
node .claude/skills/bridge-snapshots/scripts/snapshots.js "$Z2M" $DUMP crates/api/src/bridge/fixtures

# 3. list the differences by JSON path, then run the test
python3 .claude/skills/bridge-snapshots/scripts/compare.py $DUMP crates/api/src/bridge/fixtures
cargo test -p zigbee2mqtt-rs-api --lib bridge_snapshots
```

`compare.py` compares parsed values. The test also compares bytes: key order (zigbee2mqtt
sorts keys) and number formatting (`10`, not `10.0`).

Regenerate the fixtures when the input changes legitimately: the test's configuration or
records, or a zigbee2mqtt / herdsman-converters version bump. Never regenerate them to make the
test pass after a change to the rendering code. Then the failure is the finding, so fix the code.
Read `git diff` of the fixtures after regenerating. Only what the input change explains should
differ.

## Known differences

`KNOWN_DIFFERENCES` in the test lists where zigbee2mqtt-rs differs on purpose, each with its
reason: settings it doesn't support (file logging, external JS, the frontend package), its own
settings and defaults, and the moment it adds a database group missing from
`configuration.yaml`. The test writes our value into the fixture before comparing. It fails
when an entry no longer differs, so the list stays current.

`commit` of `bridge/info` (`zigbee2mqtt-rs <version>`) is ours too: the test checks the fixture's
has that form and compares the payload with the version being built, so a version bump needs no
new fixtures.

Add an entry only for a deliberate difference, with the reason. A gap in a device port (a
custom cluster or attribute metadata missing from a Rhai script) is fixed in the script, not
listed.

## When the harness lags behind

The stubs model what this version of the bridge reads from herdsman's `Controller` and the
logger. A newer zigbee2mqtt may read more and fail in the harness. In that case extend the stub
to match zigbee-herdsman's real `Controller` of the pinned version. Don't change the extension.
