---
name: debug-device
description: Debug a Zigbee device on a running zigbee2mqtt-rs (or zigbee2mqtt) instance by connecting to its frontend WebSocket to read the device list, a device's endpoints / bindings / reportings / state, watch live messages and logs, and send /set, /get or bridge requests. Use this whenever the user reports a device that misbehaves, shows wrong values (battery, temperature, ...), stops responding, fails to interview or configure, or is new / unsupported, or gives the URL of their instance (http://host:8080), even if they don't say "WebSocket" or "debug".
---

# Debug a device on a live instance

A device bug is almost always one of these:

1. The device sends something the definition doesn't map, or maps differently from herdsman-converters.
2. zigbee2mqtt-rs differs from zigbee2mqtt (herdsman / bridge / adapter behaviour).
3. The device or its firmware is quirky, so zigbee2mqtt shows the same problem.

Telling these apart takes three sources: the live instance (what the device sends and what we
publish), the herdsman-converters definition (what zigbee2mqtt would do), and the user's
experience with zigbee2mqtt. Use all three before changing code.

## 1. Connect

`scripts/z2m.py` is a standard-library Python WebSocket client for the frontend API (`/api`).
Ask the user for the instance URL if you don't have it (it's the frontend address, e.g.
`http://192.168.1.10:8080`). Pass a token only if `frontend.auth_token` is set.

```bash
export Z2M_URL=http://<host>:8080          # or --url on every call; Z2M_TOKEN / --token for auth
S=.claude/skills/debug-device/scripts/z2m.py

python3 $S devices [QUERY]                 # table: name, ieee, type, model, manufacturer, firmware, interview, availability
python3 $S device "<name|ieee|part>"       # info, definition, exposes, endpoints, binds, reportings, state, availability
python3 $S device "<name>" --exposes       # exposes in full (access bits, value ranges)
python3 $S state "<name>"                  # published state only
python3 $S snapshot -o <scratchpad>/snap.json   # every retained topic (bridge/info, bridge/devices, states, ...)
python3 $S watch -s 120 [-t "<name>"]      # live messages + bridge/logging, for 120 s
python3 $S send "<name>/set" '{"state":"ON"}' [-s 15]   # publish, then watch the device's topics
python3 $S request <name> ['<json>'] [-s 30]            # bridge/request/<name>, waits for the matching response
```

Each call opens a new connection, reads the retained topics the server sends on connect (about
1 s), then does its work. Global options (`--url`, `--token`, `--limit N` to truncate payloads,
`0` for never) go before or after the subcommand. Run `watch` in the background
(`run_in_background`) while you ask the user to press a button or re-pair the device.

**Debug lines:** `bridge/logging` carries the lines at `advanced.log_level` and above. The debug
lines, one per received Zigbee frame with its decoded payload, are forwarded only when the
instance runs with both of these (`crates/api/src/log_layer.rs`, like zigbee2mqtt):

```yaml
advanced:
  log_level: debug
  log_debug_to_mqtt_frontend: true   # read at start: restart after changing it
```

Check with `python3 $S snapshot | grep -A3 log_debug_to_mqtt_frontend` (in `bridge/info`
`config.advanced`). Then `watch -t "<ieee>"` shows the device's frames live: debug lines
start with the IEEE address; other `bridge/logging` lines are always printed. Without the setting, ask the
user for the container log instead:

```bash
docker compose logs --since 30m zigbee2mqtt | grep '<ieee>'     # needs advanced.log_level: debug
```

The debug log has these lines (from `crates/zigbee/src/incoming/mod.rs`):

```
<ieee>: <cluster> <type> <data> -> <published payload>
<ieee>: <cluster> <type> <data> (no definition)
```

`<data>` is `{"data":[..],"type":"Buffer"}` for a raw frame (Tuya and other manufacturer
clusters), the decoded attributes otherwise. Tuya datapoints that the definition doesn't map
show up as `Datapoint N not defined for 'Some("<manufacturer>")' with value V`.

`state-v2.json` in the data directory holds each device's last state with timestamps; the user
can paste it to show when a value last changed.

## 2. Look before you touch

Start read-only:

1. `devices <part of name>` → model, manufacturer, firmware (`software_build_id`), interview
   state, availability. A missing `definition` means the device is unsupported.
2. `device <name>`. Check:
   * the endpoints' input / output clusters (from the interview);
   * the bindings and configured reportings (from configure). Missing ones explain values that
     never update;
   * `definition.source`: `native` is a definition bundled from `devices/`, `external` one
     loaded from the data directory, `generated` means no definition matched;
   * the state. A value stuck since pairing hints at a wrong mapping or a dead reporting.
3. The zigbee2mqtt definition. Use the migrate-converter skill's scripts:
   ```bash
   export NODE_PATH="$(.claude/skills/migrate-converter/scripts/hc-setup.sh)"
   node .claude/skills/migrate-converter/scripts/js/hc-definition.js <MODEL>
   PYTHONPATH=.claude/skills/migrate-converter/scripts python3 -m rhaiport compare <MODEL> --manufacturer <manufName> --sw-build-id <fw>
   ```
   Then read the definition's converters (source URL in the output). The Rhai script is in
   `devices/<brand>/`: `grep -rln '<manufName or model>' devices/`.
4. Search the issue trackers for the model and manufacturer name (zigbee2mqtt and
   zigbee-herdsman-converters on GitHub). Quirky firmware is often already reported there.
5. Ask the user whether zigbee2mqtt showed the same behaviour. If it did, the cause is case 3
   above, not a zigbee2mqtt-rs bug. Fixing it is then a deliberate difference from zigbee2mqtt:
   agree on it with the user, note it in the script's header, in `docs/devices.md` "Notes", and
   in `docs/verified.yaml`.

## 3. Probe the device

These only read, but they do send Zigbee traffic:

| What | Command |
|---|---|
| Read attributes | `send "<name>/set" '{"read":{"cluster":"genBasic","attributes":["swBuildId","appVersion"]}}'` |
| A converter's `get` | `send "<name>/get" '{"state":""}'` |
| Tuya: ask for every datapoint | `send "<name>/set" '{"zclcommand":{"cluster":"manuSpecificTuya","command":"dataQuery","payload":{}}}'` |
| Configured reporting | `request device/reporting/read '{"id":"<name>","endpoint":1,"cluster":"msTemperatureMeasurement","configs":[{"attribute":"measuredValue"}]}'` |
| Health | `request health_check` |

For another endpoint publish to `<name>/<endpoint>/set`; a manufacturer specific attribute
needs `"options":{"manufacturerCode":N}` in the `read` object. Answers come back as state
updates on the device's topic (watched automatically after `send`). For details of an answer,
ask for the debug log.

**Sleepy end devices** (`type: EndDevice`, battery) only hear requests while awake: right after
a button press, a report or a re-join. A request at any other time times out, which is expected
and says nothing about the device. Ask the user to wake it (press a button) and send the probe
within a second or two, or watch while they re-pair it. Many devices send all their values at
power-up / join, which is often the best data source.

## 4. Ask first

Ask the user before anything that changes the device, the network or the configuration, even
when it would answer the question quickly:

* `/set` with real values: it moves motors, switches loads, or changes device settings;
* `request device/configure`, `device/interview`, `device/bind`, `device/unbind`,
  `device/reporting/configure`, `device/options`, `device/rename`, `device/remove`;
* `request permit_join`, `options` (changes `configuration.yaml`, e.g. `advanced.log_level`),
  `restart`, `backup`, `networkmap` (a network scan floods routers with requests).

Supported bridge requests are routed in `crates/api/src/requests/` (`bridge_request`,
`device_request`, `group_request`). Others answer `Request '<x>' is not supported by
zigbee2mqtt-rs yet`.

## 5. Fix and confirm

* A definition fix goes through the migrate-converter skill: the script in `devices/`, a test in
  `devices/src/tests/` built from the frames you saw (bytes from the debug log), `rhaiport compare`,
  and `docs/verified.yaml`.
* A fix in Rust follows `CLAUDE.md`. Add a test with the frame or sequence that triggered the
  bug.
* The user deploys the build. Then confirm on the instance with the same `device` / `state` /
  `watch` calls, and ask for the debug log of the same action.
* An open question that needs readings over days or weeks (e.g. which datapoint is the battery)
  goes to `docs/notes/<model>-<topic>.md`: what was seen (with dates and values), the
  hypotheses, what to collect and how, and what to do once it's settled.
  `docs/notes/ts0001-fingerbot-battery.md` is an example.
