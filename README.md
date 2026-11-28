# zigbee2mqtt-rs

## Supported coordinators
- Sonoff dongle-E, fw 7.4.x or newer (EZSP v13+), flow control sw


## Zigbee2mqtt compatibility
- MQTT 100% compatible
- websocket 100% compatible to re-use original web-UI
- configuration.yaml - supports subset of the features
- database.db - supports subset of the features

## Features
- [x] Device join (tested on a Dongle-E with EmberZNet 7.4.1: Nous DZ, Tuya - TS0205_smoke_2)
- [x] Device control (implemented, not yet tested on hardware)
- [x] Device active data read (implemented, not yet tested on hardware)

- [x] Availability (zigbee2mqtt `availability`: active devices pinged, passive devices timed out, `<device>/availability`)

- [x] OTA firmware updates on request (zigbee2mqtt `ota_update` API, zigbee-OTA index + own index)

## Not planned features
- Touchlink
- Scheduled / automatic OTA updates

## Rust Stack
- rsezsp (ASH + EZSP v13–v19; replaced `ezsp + ashv2`, whose `importTransientKey` encoding is wrong for EZSP v13)

## Supported devices
- Aqara
  - (SP-EUC01)[https://www.zigbee2mqtt.io/devices/SP-EUC01.html#aqara-sp-euc01]
  - (MCCGQ11LM)[https://www.zigbee2mqtt.io/devices/MCCGQ11LM.html]
- Sonoff
  - (SNZB-04)[https://www.zigbee2mqtt.io/devices/SNZB-04.html]
  - (ZBMINIR2)[https://www.zigbee2mqtt.io/devices/ZBMINIR2.html]
  - (SNZB-02LD)[https://www.zigbee2mqtt.io/devices/SNZB-02LD.html]
  - (SNZB-02)[https://www.zigbee2mqtt.io/devices/SNZB-02.html]
  - (ZBMINI)[https://www.zigbee2mqtt.io/devices/ZBMINI.html]
- Nous (d3z)[https://www.zigbee2mqtt.io/devices/DZ.html]
- Tuya (TS0205_smoke_2)[https://www.zigbee2mqtt.io/devices/TS0205_smoke_2.html]
- GIEX
  - (QT06_2)[https://www.zigbee2mqtt.io/devices/QT06_2.html]
- LIDL
  - (HG08007)[https://www.zigbee2mqtt.io/devices/HG08007.html]

### Defining devices
Basic building block define natively in rust and exposed into Rhai script via functions. Additional tweaks and extensions can be define in Rhai. Every device will have Rhai script definition - follows similar design as zigbee-herdsman-converters.

---

## PoC status

### Running

```sh
./scripts/fetch-assets.sh                 # web UI (windfront) + settings schema into ./assets
mkdir -p data && cp examples/configuration.yaml data/
# edit data/configuration.yaml: serial.port, mqtt.server, network keys of your existing z2m
cargo run --release -- --data data
```

* The device definitions (`devices/*.rhai`) are compiled into the binary (`build.rs`), so the binary is all that is
  needed (plus the optional web UI in `assets/`, the frontend API works without it). `--devices DIR` uses the scripts
  of a directory instead, e.g. `--devices devices` while editing them without rebuilding.
* `--no-adapter` runs without a dongle (API + web UI only).
* `--external-devices DIR` (optional, the directory may be missing): your own `*.rhai` definitions, same API as `devices/`. They take precedence over
  the built-in definitions for the same device (like zigbee2mqtt's external converters) and are published with
  `"source": "external"` in `bridge/devices`, so the frontend shows them as external.
* Logging: `advanced.log_level` or `RUST_LOG=zigbee2mqtt_rs=debug`.
* Stop zigbee2mqtt first, only one process can open the serial port.
* An existing zigbee2mqtt `data/` directory (configuration.yaml, database.db, state.json, coordinator_backup.json)
  can be used directly. **Make a backup first.**
* Device state is written twice: `state.json` in zigbee2mqtt's format (so the data directory still works with
  zigbee2mqtt) and `state-v2.json` with the time each property was last updated:
  `{"<ieee>": {"<property>": {"value": ..., "timestamp": <epoch ms>}}}`. On start `state-v2.json` is used; if
  `state.json` is newer (zigbee2mqtt ran in between) or the only file, its values win and properties without a known
  timestamp get the file's modification time.

### Docker

Statically linked (musl, static-pie) binary with the bundled device definitions in a `scratch` image (~15 MB:
binary, web UI, time zones). The web UI and settings schema are fetched during the build (`scripts/fetch-assets.sh`).

```sh
docker build -t zigbee2mqtt-rs .
# Raspberry Pi etc.: docker buildx build --platform linux/amd64,linux/arm64 -t zigbee2mqtt-rs .

docker run -d --name zigbee2mqtt-rs --restart unless-stopped \
  --device /dev/serial/by-id/usb-ITEAD_SONOFF_Zigbee_3.0_USB_Dongle_Plus_V2_xxxxxxxx-if00-port0 \
  -v ./data:/data -p 8080:8080 -e TZ=Europe/Prague \
  zigbee2mqtt-rs
```

* `./data` must contain `configuration.yaml` (`serial.port` = the device path passed with `--device`); database,
  state, coordinator backup and the definition index are written there.
* The web UI is served from `/app/assets/frontend` without setting `frontend.package_dir`.
* Own definitions: put `*.rhai` files into `./data/external` (`--external-devices /data/external` is the default; the
  directory is optional).
* The process runs as root (like the zigbee2mqtt image); with `--user` add `--group-add` for the serial device's
  group. `docker stop` (SIGTERM) shuts down cleanly (coordinator backup, state saved, `bridge/state` offline).

### OTA updates

Like zigbee2mqtt (zigbee-herdsman's OTA server): the frontend's OTA page or
`bridge/request/device/ota_update/check` / `.../update` (`/downgrade`, `.../update/abort`).

* Devices whose definition has `ota: true` (ZBMINIR2, SNZB-02LD, Nous DZ): `check` asks the device for its version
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
* Updates never start on their own (scheduled updates are not supported). Queries devices send by themselves are
  answered with "no image available"; `ota.disable_automatic_update_check: false` additionally checks for an update
  then (at most every `update_check_interval` minutes), it is `true` by default here (zigbee2mqtt: `false`).
* Herdsman's vendor quirks are included (block sizes for Insta / dresden elektronik / Legrand, longer timeouts for
  Bosch / Legrand / SONOFF). Tested against a simulated device only so far.

### Network startup (same as zigbee2mqtt / zigbee-herdsman ember adapter)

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

**Warning:** like zigbee2mqtt, a wrong `pan_id` / `ext_pan_id` / `network_key` in `configuration.yaml` destroys
the existing network on the dongle.

### Architecture

| Module                             | Responsibility                                                                                                                                  |
| ---------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| `src/adapter.rs`                   | Dongle-E: serial (SW flow control) → `rsezsp`; herdsman init sequence, network resume/leave/restore/form, permit join, backup, actor task       |
| `src/backup.rs`                    | `coordinator_backup.json` (zigpy open coordinator backup format)                                                                                |
| `src/zcl.rs`, `src/zdo.rs`         | ZCL/ZDO codecs, data types, Lumi struct, cluster table subset                                                                                   |
| `src/controller.rs`                | herdsman layer: request/response correlation, join/announce/leave, interview, IAS enrollment, configure, polls, converter dispatch, state cache |
| `src/devices/`                     | `Definition` model, native building blocks (`native.rs`: generic / Tuya / SONOFF, `light.rs`: lights + color), exposes, Rhai API (`script.rs`)  |
| `devices/*.rhai`                   | Device definitions, bundled into the binary by `build.rs`                                                                                       |
| `src/bridge.rs`                    | zigbee2mqtt topics: `bridge/info                                                                                                                | devices | groups | definitions | event | logging | response/*`, `<name>/set | get` |
| `src/api.rs`                       | WebSocket (`/api`, `?token=`), static web UI, MQTT (rumqttc), log forwarding                                                                    |
| `src/database.rs`, `src/config.rs` | herdsman `database.db` (unknown fields preserved), `configuration.yaml` (write-back on rename / generated keys)                                 |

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
* All definitions produce the same `exposes` and `options` JSON as zigbee2mqtt (derived from the herdsman-converters
  sources; the devices added after SP-EUC01 / SNZB-04 from current herdsman-converters master).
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
* End-to-end WebSocket test against the binary: auth (4401), retained dump + cached states, `bridge/devices`
  payload, request/response with `transaction`, rename with config write-back, `/set` routing.
* The original web UI (windfront 2.15.1) is served (HTML, assets, SPA routes).
* Adapter against a simulated EmberZNet 7.4 NCP speaking real ASH/EZSP bytes: resume, reset on network key
  mismatch, restore from backup on PAN mismatch, forming without a network, permit join (transient key layout for
  EZSP v13), backup contents; custom command encodings compared with zigbee-herdsman.

### Not verified / known gaps
* Tested on a Dongle-E (EmberZNet 7.4.1, EZSP v13): network resume, backup, pairing (Nous DZ, TS0205_smoke_2).
  EZSP v14+ is supported by rsezsp but not tested.
* Per-device link keys are not part of the backup (zigbee-herdsman does not include them either by default).
* The Green Power endpoint (242) and the default multicast groups are not registered.
* Nous DZ / TS0205_smoke_2 are paired, control / reporting are not yet confirmed on hardware.
* Poll intervals (`measurement_poll_interval`) are read when polling starts; zigbee2mqtt also applies a changed option
  immediately, here it needs a restart.
* Nous DZ `indicator_mode` is also published when the device reports it (zigbee2mqtt's converter never matches because
  the attribute is decoded as `tuyaBacklightMode`).
* MCCGQ11LM, ZBMINIR2, SNZB-02LD, SNZB-02, ZBMINI, QT06_2 and HG08007 are untested on hardware.
* Lights: `level_config` and hue correction are not implemented; where herdsman awaits a read inside a converter
  (`onLevel` on a transition to on, state after `brightness_move: stop`) the cached value is used / the read result
  arrives as a normal report.
* Availability follows zigbee2mqtt's extension: settings (`availability: true` or the object, per device
  `availability: false | {timeout, ...}`), ping (genBasic `zclVersion` read) queue with retry, jitter and backoff /
  pause, offline timer for battery devices, state read after a reconnect / announce, rename moves the retained topic.
  Published retained with QoS 1 like zigbee2mqtt. Not covered: group availability (groups are not implemented),
  applying changed settings without a restart.
* Interview: herdsman's quirks (Lumi end devices, Tuya `TS*` / `_TZ*`) mark a partly failed interview as successful.
* Configure steps are best effort (failures logged, device still marked configured).
* Not implemented: groups, binding/reporting requests from the UI, touchlink, `bridge/request/backup`, Home Assistant discovery,
  `bridge/request/options` / restart, multi-endpoint devices, MQTT over TLS.
* `bridge/definitions` publishes only the PoC's cluster subset (z2m publishes herdsman's full table).
* `bridge/info.version` reports `2.14.3` (the emulated zigbee2mqtt API version).

## License

MIT, see [LICENSE](LICENSE). The zigbee2mqtt web UI (windfront) and settings schema used at runtime are GPL-3.0
zigbee2mqtt artifacts; they are not part of this repository or the crate and are downloaded by
`scripts/fetch-assets.sh` (or the Docker build).
