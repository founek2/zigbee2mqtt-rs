# zigbee2mqtt-rs
This is a Zigbee2mqtt written in Rust that uses the same WebSocket API and MQTT as the JavaScript version — the API that Home Assistant's integration uses. Replace the JavaScript Zigbee2mqtt with this version. This makes it possible to run everything on a single computer with 512 MB RAM, such as a Raspberry Pi Zero (since memory is so expensive nowadays). 

The important thing is the small resource footprint: 4 MiB resident memory usage compared to 134.6 MiB for the reference implementation under the same workload. This is important for a small, always-on host running Home Assistant alongside everything else.

The main concern when porting Z2M to Rust is losing the power of dynamic device converters. This has been addressed by using the dynamic Rhai scripting language. The converters (see [devices](./devices/)) can be easily ported 1:1 from the Zigbee Herdsman Converters JavaScript definitions ([zigbee-herdsman-converters](https://github.com/Koenkk/zigbee-herdsman-converters/tree/master)). The converter scripts are then compiled on startup (only those needed for paired devices) and mostly into native Rust, so they perform at their best. Custom functions defined in Rhai run via the Rhai engine, which has sufficient performance for this purpose.

| measurement  | Z2M    | Z2M (rust) | improvement  |
| ------------ | ------ | ---------- | ------------ |
| memory usage | 130 MB | 5MB        | 26x less     |
| files        | 7 361  | 1          | 7 361x fewer |
| size         | 80 MB  | 15 MB      | 5x smaller   |

## How to use it
Just replace docker image `koenkk/zigbee2mqtt` with `docker-registry.iotdomu.cz/founek2/zigbee2mqtt-rs:latest`. Or you install it directly via `cargo install zigbee2mqtt-rs`. 

> It should work out of box, but be sure to always backup your data just in case

## Supported coordinators
- EmberZNet, fw 7.4.x or newer (EZSP v13+), e.g. Sonoff ZBDongle-E: `serial.adapter: ember` (the default),
  software flow control. Tested on hardware with EmberZNet 7.4.1 (EZSP v13), 8.0.X/8.2.X (EZSP v14/v18) and 9.1.X (EZSP v19).
- Texas Instruments Z-Stack 3.x.0 / 3.0.x, e.g. CC2652P / CC2652R / CC1352P (Sonoff ZBDongle-P, SMLIGHT,
  Electrolama): `serial.adapter: zstack`. Not yet tested on hardware, see the known gaps below.
- Network attached adapters and ser2net: `serial.port: tcp://<host>:<port>` like zigbee2mqtt (both adapters,
  tested against the simulator only; `baudrate` / `rtscts` do not apply). TCP keepalive notices a dead connection
  within ~30 s. Like zigbee2mqtt, a lost adapter (serial or TCP) stops the program with an error, so run it under a
  supervisor that restarts it (systemd `Restart=on-failure`, Docker `restart: unless-stopped`).


## Zigbee2mqtt compatibility
- MQTT 100% compatible
- websocket 100% compatible to re-use original web-UI (implemented topics and requests: [docs/api.md](docs/api.md))
- configuration.yaml - supports subset of the features
- `ZIGBEE2MQTT_CONFIG_*` environment variables override settings with zigbee2mqtt's names
  (`ZIGBEE2MQTT_CONFIG_SERIAL_PORT`, `ZIGBEE2MQTT_CONFIG_MQTT_BASE_TOPIC`, ...). Unlike zigbee2mqtt they are never
  written to configuration.yaml (removing a variable brings back the file's value), an invalid number is an error
  instead of `NaN`, and only settings zigbee2mqtt-rs uses can be set (others are logged and ignored). A setting a
  variable sets can't be changed through `bridge/request/options` (the frontend gets an error naming the variable)
- database.db - supports subset of the features
- Settings in effect are reported in `bridge/info` (env overrides included); settings that are not implemented are
  reported with the value zigbee2mqtt-rs actually uses (e.g. `advanced.log_output: ["console"]`)
- Changed settings (`bridge/request/options`, `device/options`, `group/options`) take effect right away unless
  zigbee2mqtt's settings schema marks them `requiresRestart` (a flag on an object covers its fields: all of
  `availability`, `mqtt`, `serial`, `homeassistant`, `health.interval`, ...). Then `restart_required` is set until the
  next start. Unlike zigbee2mqtt, a flagged setting asks for a restart only when its value changed: the web UI sends a
  whole settings tab, and zigbee2mqtt asks for a restart on every save of the Advanced tab. Settings of zigbee2mqtt-rs
  only (`mqtt.enabled`, `advanced.cache_state_save_interval`, ...) declare their own flag
- `passlist` / `blocklist` also apply to Green Power devices. zigbee-herdsman creates a Green Power device on its
  commissioning frame without asking zigbee2mqtt's join filter, so zigbee2mqtt lets a blocked or unlisted Green Power
  device join; zigbee2mqtt-rs ignores its commissioning (no pairing is sent, no device is created)

## Features
- ✅ Device join (tested on a Dongle-E with EmberZNet 7.4.1: Nous DZ, Tuya - TS0205_smoke_2)
- ✅ Device control (implemented, not yet tested on hardware)
- ✅ Device active data read (implemented, not yet tested on hardware)
- ✅ Availability (zigbee2mqtt `availability`: active devices pinged, passive devices timed out, `<device>/availability`)
- ✅ OTA firmware updates on request or scheduled (zigbee2mqtt `ota_update` API, zigbee-OTA index + own index)
- ✅ Home Assistant MQTT discovery (zigbee2mqtt `homeassistant`, identical discovery messages)
- ✅ Groups and scenes (`scene_store` / `scene_recall` / `scene_add` / `scene_remove`, device endpoints and groups)
- ✅ Autogenerate definition for unknown device
- ✅ Green Power devices (commissioning, generic `GreenPower_<id>` definitions with `action` / `payload`, the vendor
  definitions: EnOcean PTM 215Z / 215ZE / 216Z, Philips Hue Tap, Legrand, Sunricher, LED-Trading, Schneider
  Electric / ELKO PowerTag; implemented, not yet tested on hardware)

## Not planned features
- Touchlink

## Rust Stack
- zigbee2mqtt-rs-ezsp (patched rsezsp, in this workspace: `crates/ezsp/`)
- zigbee2mqtt-rs-derive (`#[derive(EnvOverride)]` for the settings, `crates/derive/`)
- zigbee-znp

## Supported devices
4197 definitions from 381 brands (among them Philips Hue, Tuya, Innr, Aqara, Gledopto, SONOFF, LEDVANCE, Namron, ADEO, OSRAM, Nous, Paulmann, Heiman) are ported. The list, with porting state,
hardware verification and dates, is in [docs/devices.md](docs/devices.md).

### Defining devices
Basic building block define natively in rust and exposed into Rhai script via functions. Additional tweaks and extensions can be define in Rhai. Every device will have Rhai script definition - follows similar design as zigbee-herdsman-converters.

Layout: one folder per brand, one file per device: `devices/<brand>/<device>.rhai` (e.g. `devices/sonoff/snzb_02ld.rhai`). Porting a definition from zigbee-herdsman-converters is described by the Claude Code skill in `.claude/skills/migrate-converter/`.

---

## Documentation

### Running

```sh
./scripts/fetch-assets.sh                 # web UI (windfront) + settings schema into ./assets
mkdir -p data && cp examples/configuration.yaml data/
# edit data/configuration.yaml: serial.port, mqtt.server, network keys of your existing z2m
cargo run --release -- --data data
```

* The device definitions (`devices/<brand>/<device>.rhai`) are compiled into the binary (build script `devices/build.rs`), so the binary is all that is
  needed (plus the optional web UI in `assets/`, the frontend API works without it). `--devices DIR` uses the scripts
  of a directory instead, e.g. `--devices devices` while editing them without rebuilding.
* `--data DIR` is the data directory (configuration.yaml, database.db, ...), `data` by default. `ZIGBEE2MQTT_DATA`
  (like zigbee2mqtt) overrides both, also the Docker image's `--data /app/data`.
* `--no-adapter` runs without a dongle (API + web UI only).
* `--assets DIR` holds the web UI (`DIR/frontend`, served when `frontend.package_dir` isn't set) and the settings schema
  that `scripts/fetch-assets.sh` downloads; by default `assets` next to the executable, else `assets` in the working
  directory.
* `--external-devices DIR` (optional, the directory may be missing): your own `*.rhai` definitions (directly or in subfolders, e.g. one per brand), same API as `devices/`. They take precedence over
  the built-in definitions for the same device (like zigbee2mqtt's external converters) and are published with
  `"source": "external"` in `bridge/devices`, so the frontend shows them as external.
* Logging: `advanced.log_level` or `RUST_LOG=zigbee2mqtt_rs=debug`. `bridge/logging` (MQTT and the web UI) carries
  the lines at `advanced.log_level` and above, debug lines only with `advanced.log_debug_to_mqtt_frontend: true`
  (read at start, like zigbee2mqtt).
* Stop zigbee2mqtt first, only one process can open the serial port.
* An existing zigbee2mqtt `data/` directory (configuration.yaml, database.db, state.json, coordinator_backup.json)
  can be used directly. **Make a backup first.**
* Device state is kept in `state-v2.json` with the time each property was last updated:
  `{"<ieee>": {"<property>": {"value": ..., "timestamp": <epoch ms>}}}`. zigbee2mqtt's `state.json` is only read
  when there is no `state-v2.json` yet (its properties get the file's modification time) and is never written, so
  zigbee2mqtt run on the same data directory later starts from its own, older state. Like zigbee2mqtt, the state is
  written every 5 minutes (when it changed) and at shutdown, never with `advanced.cache_state_persistent: false`.
  `advanced.cache_state_save_interval` (seconds, zigbee2mqtt-rs only; env
  `ZIGBEE2MQTT_CONFIG_ADVANCED_CACHE_STATE_SAVE_INTERVAL`) changes the interval (0: only at shutdown); it is read at start.

### Docker

Statically linked (musl, static-pie) binary with the bundled device definitions in a `scratch` image (~15 MB:
binary, web UI, time zones). The web UI and settings schema are fetched during the build (`scripts/fetch-assets.sh`).

```sh
docker build -t zigbee2mqtt-rs .
# Raspberry Pi etc.: docker buildx build --platform linux/amd64,linux/arm64 -t zigbee2mqtt-rs .

docker run -d --name zigbee2mqtt-rs --restart unless-stopped \
  --device /dev/serial/by-id/usb-ITEAD_SONOFF_Zigbee_3.0_USB_Dongle_Plus_V2_xxxxxxxx-if00-port0 \
  -v ./data:/app/data -p 8080:8080 -e TZ=Europe/Prague \
  zigbee2mqtt-rs
```

* `./data` must contain `configuration.yaml` (`serial.port` = the device path passed with `--device`); database,
  state, coordinator backup and the definition index are written there.
* The web UI is served from `/app/assets/frontend` without setting `frontend.package_dir`.
* Own definitions: put `*.rhai` files into `./data/external` (`--external-devices /app/data/external` is the default; the
  directory is optional).
* The process runs as root (like the zigbee2mqtt image); with `--user` add `--group-add` for the serial device's
  group. `docker stop` (SIGTERM) shuts down cleanly (coordinator backup, state saved, `bridge/state` offline).
  A restart from the frontend (`bridge/request/restart`) shuts down the same way and starts the program again in
  the same process.
* Devices without a definition get one generated from their clusters (like zigbee2mqtt: shown as not supported, with
  `source: generated`). "Generate external definition" in the frontend returns that definition as a `*.rhai` script
  to save in `./data/external` and adjust.

### OTA updates

Like zigbee2mqtt (zigbee-herdsman's OTA server): the frontend's OTA page or
`bridge/request/device/ota_update/check` / `.../update` / `.../schedule` / `.../unschedule` (`/downgrade`,
`.../update/abort`).

* Devices whose definition has `ota: true` (e.g. ZBMINIR2, SNZB-02LD, Nous DZ, SP-EUC01): `check` asks the device for its version
  (Image Notify), looks the image up in the [zigbee-OTA](https://github.com/Koenkk/zigbee-OTA) index and publishes
  `update: {state, installed_version, latest_version, latest_source, latest_release_notes}` in the device state;
  `update` downloads the image (HTTPS, SHA-512 verified), transfers it block by block with progress / remaining
  time, waits for the device to restart and re-interviews it. Requests may name an index or image (`url`, URL or path
  relative to the data directory) or carry the image (`hex: {data, file_name}`), and override
  `image_block_request_timeout`, `image_block_response_delay`, `default_maximum_data_size`.
* Own index: `ota.zigbee_ota_override_index_location` (URL, absolute path or relative to the data directory), its
  entries win over zigbee-OTA; local images may omit `imageType` / `manufacturerCode` / `fileVersion`, they are read
  from the file:
  ```json
  [{"url": "ota/my_firmware.ota", "releaseNotes": "..."}]
  ```
* Scheduled updates (`ota_update/schedule`) run on the device's next Query Next Image Request and stay in
  `database.db` (`scheduledOta`) until an update succeeds or `unschedule` cancels them.
* Otherwise updates never start on their own. Queries devices send by themselves are answered with "no image
  available"; `ota.disable_automatic_update_check: false` additionally checks for an update
  then (at most every `update_check_interval` minutes), it is `true` by default here (zigbee2mqtt: `false`).
* Herdsman's vendor quirks are included (block sizes for Insta / dresden elektronik / Legrand, longer timeouts for
  Bosch / Legrand / SONOFF). Tested against a simulated device only so far.

### Home Assistant

`homeassistant: true` (or an object with `discovery_topic`, `status_topic`, `legacy_action_sensor`,
`experimental_event_entities`) enables MQTT discovery like zigbee2mqtt's `homeassistant` extension:

* Every interviewed device with a definition gets retained configs under
  `homeassistant/<component>/<ieee>/<object_id>/config`, built from its exposes with zigbee2mqtt's mapping and lookup
  tables (lights, switches, sensors, binary sensors, numbers, selects, buttons, texts, climate, covers, locks, fans,
  sirens, events, scenes), plus `last_seen` (when enabled) and a firmware `update` entity for OTA capable devices. Entity
  ids, unique ids, availability and device info are the same as zigbee2mqtt's, so switching an existing Home
  Assistant installation keeps its entities.
* The bridge gets its entities (connection state, permit join, version, ...).
* Groups with members get configs under `homeassistant/<component>/<encoded base topic>_<group id>/<object_id>/config`
  like zigbee2mqtt: one light / switch / lock / cover entity per kind of member expose (color modes and color
  temperature range all members support), with `group` listing the members' entities so Home Assistant groups them.
  Membership changes rediscover the group; renaming and removing it work like for devices.
* `action`s become MQTT device triggers (published when a value is first seen) and are republished on
  `<friendly_name>/action`; `experimental_event_entities` adds an `event` entity, `legacy_action_sensor` the old
  sensor (reset to `""` after each action).
* At startup the retained configs are read back for 5 s: unchanged ones are not published again, those of removed
  entities are cleared. Removing a device clears its configs; a rename with "update Home Assistant entity ID"
  (`homeassistant_rename`) clears them first.
* When Home Assistant publishes `online` on `homeassistant/status`, the cached states are republished after 30 s.
* Per device in `devices.<ieee>`: `homeassistant: false` excludes the device, `homeassistant: {name: ..., <object_id>:
  null | {type, object_id, ...}}` overrides like in zigbee2mqtt. `frontend.url` sets the `configuration_url` links.
* Only a hash of each published config is kept in memory.

### Network startup (same as zigbee2mqtt / zigbee-herdsman)

EmberZNet (zigbee-herdsman `ember` adapter):

1. The network on the dongle is compared with `configuration.yaml`: coordinator role, `pan_id`, `ext_pan_id` and
   `network_key` (exported from the dongle). If they match, the network is **resumed**; if the configured
   `channel` differs, the channel is changed over the air (Mgmt_NWK_Update_req).
2. On a mismatch the dongle **leaves** its network. Then, if `coordinator_backup.json` matches the configuration
   (PAN, extended PAN, channel, network key), the network is **restored** from it (network key frame counter and
   hashed TC link key included; paired devices keep working).
3. Otherwise a new network is **formed** from the configuration ("reset"): `database.db` is copied to
   `database.db.backup` and cleared, all devices have to be paired again.
4. `coordinator_backup.json` (open coordinator backup format, compatible with zigbee2mqtt) is written after a reset,
   when it is missing, once a day and on shutdown.

Z-Stack (zigbee-herdsman `zstack` adapter manager): the adapter state (`ZCD_NV_HAS_CONFIGURED_ZSTACK3`, NIB,
active network key) is compared with the configuration and `coordinator_backup.json`:

1. Configured and matching the configuration → **resumed** (the channel is changed over the air if it differs).
2. Not matching, but `coordinator_backup.json` matches the configuration → **restored**: a random provisioning
   network is commissioned, then the NIB (PAN, channel, extended PAN), network key, TC link key seed, frame counters
   (+2500) and coordinator IEEE address are written to NV and the adapter restarted.
3. Otherwise a new network is commissioned (BDB formation) from the configuration ("reset").
4. If the adapter matches the backup but not the configuration, startup stops with an error (like zigbee-herdsman),
   so a typo in `configuration.yaml` cannot wipe the network.

**Warning:** like zigbee2mqtt, a wrong `pan_id` / `ext_pan_id` / `network_key` in `configuration.yaml` destroys
the existing network on the dongle.

### Architecture

| Module                          | Responsibility                                                                                                                                                                                       |
| ------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `crates/adapter/src/lib.rs`     | `Adapter` trait (send unicast / ZDO broadcast, permit join, backup) and `serial.adapter` dispatch                                                                                                    |
| `crates/adapter/src/ezsp/`      | EmberZNet: serial (SW flow control) → `rsezsp`; herdsman init sequence, network resume/leave/restore/form, actor task                                                                                |
| `crates/adapter/src/znp/`       | Z-Stack: `zigbee-znp` client; herdsman adapter manager (startup strategy, commissioning, NV restore, NIB), AF / ZDO messaging                                                                        |
| `crates/adapter/src/port.rs`    | The adapter's byte stream: serial port or `tcp://` connection                                                                                                                                        |
| `crates/adapter/src/backup.rs`  | `coordinator_backup.json` (zigpy open coordinator backup format, EmberZNet and Z-Stack metadata)                                                                                                     |
| `crates/protocol/`              | Pure codecs: ZCL (frame, data types, Lumi struct, cluster table subset), ZDO, genOta ids                                                                                                             |
| `crates/zigbee/`                | `Zigbee`: request/response correlation, join/announce/leave, interview, IAS enrollment, configure, polls, converter dispatch, executing actions; emits `CoreEvent`s through its host                 |
| `crates/app/`                   | `App`: names, options, settings, device / group state, groups, `set` / `get`, remove / rename, persistence, events, extensions (`availability/`, `ota/`: index, image, update session, requests); the core's `Host`                                                   |
| `devices/src/`                  | `Definition` model and registry; building blocks: `converters/` (fz / tz), `extends/` (modern extends), `light/` (lights + color), `vendors/` (Tuya, SONOFF, Shelly), exposes; Rhai API in `script/` |
| `devices/<brand>/<device>.rhai` | Device definitions, one folder per brand, one file per device, bundled into the binary by `devices/build.rs`                                                                                            |
| `crates/api/`                   | zigbee2mqtt topics: `bridge/info`, `bridge/devices`, `bridge/event`, `bridge/response/*`, …, device state, `<name>/set` / `get`; Home Assistant discovery (`homeassistant/discovery/`: exposes → configs, zigbee2mqtt lookup tables in `lookup.json`); the message bus, log forwarding |
| `crates/transport/`             | WebSocket (`/api`, `?token=`) and static web UI, MQTT (rumqttc)                                                                                                                      |
| `crates/model/`, `crates/app/src/config/` | herdsman `database.db` (unknown fields preserved), `configuration.yaml` (write-back on rename / generated keys)                                                                                      |

### Device script API

```rhai
device(#{
    zigbee_model: ["lumi.plug.maeu01"],          // and/or fingerprint: [#{ model_id, manufacturer_name, type, endpoints, priority }]
    white_label: [ #{ vendor, model, description, fingerprint: [...] } ],   // herdsman whiteLabel with fingerprint
    model: "SP-EUC01", vendor: "Aqara", description: "Smart plug EU",
    device_type: "Router",                        // forceDeviceType
    exposes: [ e::switch_(), e::power(), e::numeric("x", access::STATE).with_unit("W") ],
    extend:  [ battery(#{ voltage: true }), ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1"] }) ],
    from_zigbee: [ fz::on_off(), #{ cluster: "genBasic", types: ["attributeReport"], convert: |msg, meta| #{ ... } } ],
    to_zigbee:   [ tz::on_off(), #{ key: ["x"], convert_set: |key, value, meta| #{ actions: [...], state: #{...} },
                                               convert_get: |key, meta| [ zcl::read("cluster", ["attr"]) ] } ],
    configure: [ zcl::bind("genOnOff"), zcl::report("genOnOff", "onOff", 0, 3600, 0) ],
    poll: #{ interval: 1800, option: "x_poll_interval", actions: [ zcl::read("genDeviceTempCfg", ["currentTemperature"]) ] },
});
```

* Modern extends (native): `on_off`, `light`, `battery`, `ias_zone_alarm`, `temperature`, `humidity`, `identify`,
  `binary` / `numeric` / `enum_lookup` (any attribute, incl. custom clusters), `custom_cluster(name, id, #{..})`
  (`deviceAddCustomCluster`, names are per definition), `bind_cluster`, `force_power_source`, `quirk_checkin_interval`.
* Tuya: `tuya::base(#{ time_start, force_time_updates })`, `tuya::light(#{..})`, `tuya::electricity_measurement_poll()`,
  datapoints `tuya::dp_value(dp)` / `tuya::send_dp(dp, tuya::DP_VALUE, v)`.
* SONOFF: `sonoff::ewelink_cluster()`, `sonoff::external_switch_trigger_mode()`, `sonoff::inching_control_set()`,
  `sonoff::external_switch_actions(#{ min_version, model_id })` (exposes depend on the device's firmware).
* `zcl::save_attributes(cluster, #{..})` = herdsman `saveClusterAttributeKeyValue`, `zcl::set_power_source(..)`.
* Device lookup follows herdsman `findByDevice`: candidates by modelID, fingerprint (priority) before zigbee model, then a
  white label with a matching fingerprint changes model / vendor / description (e.g. an eWeLink branded SNZB-04 is
  `SNZB-04_eWeLink`, like in zigbee2mqtt).
* `/set` follows zigbee2mqtt: the whole message is `meta.message`, `state` / `brightness` first (last for OFF), a
  converter handling several keys runs once, the optimistic state is published once.
* Definitions are loaded lazily: at startup only an index (model IDs, fingerprints, white labels) is built and cached in
  `<data>/device_definitions_index.json` (per script, refreshed when its size / mtime changes). A script is compiled
  when a paired or joining device needs it, and only its functions are kept (needed by Rhai converters). White labels
  share the body of their definition. Measured: 550 definitions cost ~1 MB (was ~28 MB when all were compiled), indexing
  takes ~70 ms without and ~5 ms with the cache. A changed script needs a restart.
* Script converters are pure: `from_zigbee` returns a state map, `to_zigbee` returns actions
  (`zcl::read/write/command/bind/report`), Rust executes them.
* Rhai keywords get a trailing underscore: `e::switch_()`, `e::enum_()`.
* Script functions cannot see top-level `const`s at call time; use module constants such as `lumi::MANUFACTURER_CODE`.
* Exposes, options (calibration / precision / converter options) and precision rounding follow
  herdsman-converters' `prepareDefinition` / `postProcessConvertedFromZigbeeMessage`.

### Verified (`cargo test`)
* All definitions produce the same `exposes` and `options` JSON as zigbee2mqtt (compared against
  zigbee-herdsman-converters 26.125.0 with `.claude/skills/migrate-converter/scripts/compare.py`).
* Converters: SNZB-04 contact/battery, SP-EUC01 on/off, electrical measurement with divisors, Lumi `0xFF01`/`0xF7`
  struct decoding in Rhai, Lumi setting writes with manufacturer code; Nous DZ electrical measurement with stored divisors,
  power outage memory / indicator mode, measurement polling and its option; TS0205_smoke_2 smoke/tamper/battery and
  configure; Tuya time sync payload; fingerprint priority.
* MCCGQ11LM Lumi struct (voltage → battery 2850..3000 mV, trigger / power outage count, contact); ZBMINIR2 eWeLink
  cluster attributes (incl. manufacturer specific `radioPower`), inching payload with checksum, firmware dependent
  actions; SNZB-02LD custom cluster enum / scaled numeric; SNZB-02 temperature filter, white labels, fingerprints with
  endpoints; ZBMINI `onWithTimedOff`; QT06_2 Tuya datapoints both ways, forced hourly time sync; HG08007 TS0505B
  transition fix, brightness restore after off with transition, RGB → xy (red fix), color temperature presets and
  clamping, color sync, effects, Tuya do-not-disturb / color power-on behavior; color math against herdsman values.
* ZCL/ZDO codecs, database round-trip with unknown fields.
* Home Assistant discovery: the messages for every bundled device and the bridge are identical to what zigbee2mqtt
  2.14.3's extension publishes for the same exposes (both with defaults and with event entities / legacy action
  sensor, checked by running zigbee2mqtt's code on the dump of
  `cargo test dump_discovery_for_comparison -- --ignored`); groups of lights, switches on several endpoints
  and covers are compared on every test run with a fixture generated by zigbee2mqtt's code (`groups_match_zigbee2mqtt`,
  byte-identical). How to run the comparisons and regenerate the fixture: the `ha-discovery` skill in
  `.claude/skills/`; startup read-back (unchanged
  skipped, stale cleared), device triggers, rename, removal, group membership changes, Home Assistant birth message;
  startup against a real MQTT broker.
* End-to-end WebSocket test against the binary: auth (4401), retained dump + cached states, `bridge/devices`
  payload, request/response with `transaction`, rename with config write-back, `/set` routing, `options`,
  `bridge/health`, `networkmap`, bind / reporting requests (see [docs/api.md](docs/api.md#tests)).
* The original web UI (windfront 2.15.1) is served (HTML, assets, SPA routes).
* Both adapters run against [`zigbee-sim`](https://crates.io/crates/zigbee-sim), which speaks real ASH/EZSP and
  ZNP bytes over an in-memory pipe and keeps its network across reconnects like a dongle's NV memory:
  * EmberZNet 7.4.4 (EZSP v13): resume, reset on network key mismatch, restore from backup on PAN mismatch
    (hashed TC link key, frame counter), forming without a network, permit join, backup contents; custom command
    encodings compared with zigbee-herdsman.
  * Z-Stack 3.x.0: commissioning, backup, permit join, restore onto a new adapter (key, frame counter, IEEE
    address), a plug joining and being interviewed through the controller, OTA check and update end to end
    (download, install, announce); startup strategy decisions and both NIB layouts (110 / 116 bytes) against
    herdsman.
  * Not covered: joining over EZSP. zigbee-sim 0.4.0 only accepts the well-known transient key imported for EUI64
    `0000000000000000`, zigbee-herdsman uses `ffffffffffffffff`; the test is `#[ignore]`d until the simulator
    accepts it.

### Not verified / known gaps
* Per device hardware verification and porting gaps: [docs/devices.md](docs/devices.md).
* Home Assistant: definitions cannot override discovery payloads (herdsman's `meta.overrideHaDiscoveryPayload`). Discovery output was
  compared with zigbee2mqtt 2.14.3's extension for all bundled devices (identical), not yet with a live Home
  Assistant.
* Tested on Dongle-E hardware (EmberZNet 7.4.1 to 9.1.X, EZSP v13 to v19): network resume, backup, pairing (Nous DZ,
  TS0205_smoke_2).
* Z-Stack is tested against a simulator only. Not verified: CC2531 / Z-Stack 1.2 (not supported), the simulator
  keeps no NIB (the NIB rewrite on restore is covered by unit tests only), the recovery of a failed
  `AF_DATA_CONFIRM` or a missing response leaves out herdsman's route discovery, network address check and
  association table rewrite (zigbee-znp lacks the commands; the retries and pauses are there), and ZDO requests use the generic `ZDO_SEND_DATA` command, so the firmware
  must implement it (current Z-Stack 3.x.0 builds do; older firmware has not been checked).
* Per-device link keys are not part of the backup (zigbee-herdsman does not include them either by default).
* Green Power follows zigbee-herdsman's controller: the coordinator registers endpoint 242 (on EmberZNet with the
  Green Power group in the multicast table; an NCP that refuses `setMulticastTableEntry` is warned about and keeps
  running), commissioning (with a commissioning reply for devices that receive), decommissioning, channel requests,
  decryption of fully encrypted frames with the device's key (the MIC is not checked, as in herdsman), commissioning
  mode with `permit_join`, and removal by a pairing. Not tested on hardware.
* Availability follows zigbee2mqtt's extension: settings (`availability: true` or the object, per device
  `availability: false | {timeout, ...}`), ping (genBasic `zclVersion` read) queue with retry, jitter and backoff /
  pause, offline timer for battery devices, state read after a reconnect / announce, rename moves the retained topic.
  Published retained with QoS 1 like zigbee2mqtt. Groups are online while one of their members is (when
  availability is enabled for all members). Changed settings apply to the next check (zigbee2mqtt reads them the same
  way, yet asks for a restart).
* Interview: herdsman's quirks (Lumi end devices, Tuya `TS*` / `_TZ*`) mark a partly failed interview as successful.
* Configure steps are best effort (failures logged, device still marked configured).
* MQTT: `mqtt://` and `mqtts://` (TLS with rustls: `ca`, `cert` / `key`, `reject_unauthorized`, `server_name`),
  `keepalive`, `include_device_information`, `force_disable_retain`, per device / group `retain` and `qos` (0, 1 or
  2) of state messages. MQTT 3.1.1 (`version: 4`, the default) and
  MQTT 5 (`version: 5`: `maximum_packet_size`, per device / group `retention` as the message expiry of state
  messages, the broker's disconnect reason logged). MQTT 3.1 (`version: 3`) is not supported (rumqttc has no 3.1).
  `server_name` changes the name the certificate is verified against, not the SNI (always the host).
* `advanced`: `cache_state`, `cache_state_persistent`, `cache_state_send_on_startup`, `elapsed`, `output` (`json`,
  `attribute`, `attribute_and_json`), `transmit_power`, `adapter_concurrent` (requests running at once, as in
  herdsman: a request keeps its place until its response, and requests to one device run one at a time, in order;
  without it herdsman's defaults: 16, 2 on Z-Stack older than 3.x.0) are supported. `adapter_delay` is not (herdsman's EmberZNet and Z-Stack adapters
  ignore it). `log_level` and `log_debug_to_mqtt_frontend` are supported, other logging options are not
  (`log_namespaced_levels`, `log_debug_namespace_ignore`, log files, `timestamp_format`; reported only), nor are
  `serial.disable_led` and `enable_external_js`.
* MQTT / WebSocket API coverage (requests, `bridge/*` topics, groups, ...): [docs/api.md](docs/api.md).
* `bridge/info.version` reports `2.14.3` (the emulated zigbee2mqtt API version).

## License

MIT, see [LICENSE](LICENSE). The zigbee2mqtt web UI (windfront) and settings schema used at runtime are GPL-3.0
zigbee2mqtt artifacts; they are not part of this repository or the crate and are downloaded by
`scripts/fetch-assets.sh` (or the Docker build).
