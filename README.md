# Zigbee2mqtt-r

## Supported coordinators
- Sonoff dongle-E, fw 7.4.x or newer (EZSP v13+), flow control sw


## Zigbee2mqtt compatibility
- MQTT 100% compatible
- websocket 100% compatible to re-use original web-UI
- configuration.yaml - supports subset of the features
- database.db - supports subset of the features

## Features
[x] Device join (implemented, not yet tested on hardware)
[x] Device control (implemented, not yet tested on hardware)
[x] Device active data read (implemented, not yet tested on hardware)

## Not planned features
- OTA
- Touchlink

## Rust Stack
- rsezsp (ASH + EZSP v13–v19; replaced `ezsp + ashv2`, whose `importTransientKey` encoding is wrong for EZSP v13)

## Supported devices
- Aqara (SP-EUC01)[https://www.zigbee2mqtt.io/devices/SP-EUC01.html#aqara-sp-euc01]
- Sonoff (SNZB-04)[https://www.zigbee2mqtt.io/devices/SNZB-04.html]
- Nous (d3z)[https://www.zigbee2mqtt.io/devices/DZ.html]
- Tuya (TS0205_smoke_2)[https://www.zigbee2mqtt.io/devices/TS0205_smoke_2.html]

### Defining devices
Basic building block define natively in rust and exposed into Rhai script via functions. Additional tweaks and extensions can be define in Rhai. Every device will have Rhai script definition - follows similar design as zigbee-herdsman-converters.

---

## PoC status

### Running

```sh
./scripts/fetch-assets.sh                 # web UI (windfront) + settings schema into ./assets
mkdir -p data && cp examples/configuration.yaml data/
# edit data/configuration.yaml: serial.port, mqtt.server, network keys of your existing z2m
cargo run --release -- --data data --devices devices
```

* `--no-adapter` runs without a dongle (API + web UI only).
* Logging: `advanced.log_level` or `RUST_LOG=zigbee2mqtt_rs=debug`.
* Stop zigbee2mqtt first, only one process can open the serial port.
* An existing zigbee2mqtt `data/` directory (configuration.yaml, database.db, state.json, coordinator_backup.json)
  can be used directly. **Make a backup first.**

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
| `src/devices/`                     | `Definition` model, native building blocks (`native.rs`), exposes (`exposes.rs`), Rhai API (`script.rs`)                                        |
| `devices/*.rhai`                   | Device definitions                                                                                                                              |
| `src/bridge.rs`                    | zigbee2mqtt topics: `bridge/info                                                                                                                | devices | groups | definitions | event | logging | response/*`, `<name>/set | get` |
| `src/api.rs`                       | WebSocket (`/api`, `?token=`), static web UI, MQTT (rumqttc), log forwarding                                                                    |
| `src/database.rs`, `src/config.rs` | herdsman `database.db` (unknown fields preserved), `configuration.yaml` (write-back on rename / generated keys)                                 |

### Device script API

```rhai
device(#{
    zigbee_model: ["lumi.plug.maeu01"],          // or fingerprint: [#{ model_id, manufacturer_name }]
    model: "SP-EUC01", vendor: "Aqara", description: "Smart plug EU",
    device_type: "Router",                        // forceDeviceType
    exposes: [ e::switch_(), e::power(), e::numeric("x", access::STATE).with_unit("W") ],
    extend:  [ battery(#{ voltage: true }), ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1"] }) ],
    from_zigbee: [ fz::on_off(), #{ cluster: "genBasic", types: ["attributeReport"], convert: |msg, meta| #{ ... } } ],
    to_zigbee:   [ tz::on_off(), #{ key: ["x"], convert_set: |key, value, meta| #{ actions: [...], state: #{...} },
                                               convert_get: |key, meta| [ zcl::read("cluster", ["attr"]) ] } ],
    configure: [ zcl::bind("genOnOff"), zcl::report("genOnOff", "onOff", 0, 3600, 0) ],
    poll: #{ interval: 1800, actions: [ zcl::read("genDeviceTempCfg", ["currentTemperature"]) ] },
});
```

* Script converters are pure: `from_zigbee` returns a state map, `to_zigbee` returns actions
  (`zcl::read/write/command/bind/report`), Rust executes them.
* Rhai keywords get a trailing underscore: `e::switch_()`, `e::enum_()`.
* Script functions cannot see top-level `const`s at call time; use module constants such as `lumi::MANUFACTURER_CODE`.
* Exposes, options (calibration / precision / converter options) and precision rounding follow
  herdsman-converters' `prepareDefinition` / `postProcessConvertedFromZigbeeMessage`.

### Verified (`cargo test`)
* Both definitions produce the same `exposes` and `options` JSON as zigbee2mqtt 2.14.3 / herdsman-converters 26.125.0
  (derived from the converter sources).
* Converters: SNZB-04 contact/battery, SP-EUC01 on/off, electrical measurement with divisors, Lumi `0xFF01`/`0xF7`
  struct decoding in Rhai, Lumi setting writes with manufacturer code.
* ZCL/ZDO codecs, database round-trip with unknown fields.
* End-to-end WebSocket test against the binary: auth (4401), retained dump + cached states, `bridge/devices`
  payload, request/response with `transaction`, rename with config write-back, `/set` routing.
* The original web UI (windfront 2.15.1) is served (HTML, assets, SPA routes).
* Adapter against a simulated EmberZNet 7.4 NCP speaking real ASH/EZSP bytes: resume, reset on network key
  mismatch, restore from backup on PAN mismatch, forming without a network, permit join (transient key layout for
  EZSP v13), backup contents; custom command encodings compared with zigbee-herdsman.

### Not verified / known gaps
* **Nothing has run against a real Dongle-E yet.** rsezsp itself is hardware-tested on a Dongle-E with
  EmberZNet 7.4.4; the commands added here (leave network, set value, clear key table, concentrator, source route
  discovery mode) follow zigbee-herdsman's encodings but are untested on hardware. EZSP v14+ is supported by rsezsp
  but not tested.
* Per-device link keys are not part of the backup (zigbee-herdsman does not include them either by default).
* The Green Power endpoint (242) and the default multicast groups are not registered.
* Configure steps are best effort (failures logged, device still marked configured).
* Not implemented: groups, binding/reporting requests from the UI, touchlink, `bridge/request/backup`, Home Assistant discovery,
  availability, `bridge/request/options` / restart, multi-endpoint devices, MQTT over TLS.
* `bridge/definitions` publishes only the PoC's cluster subset (z2m publishes herdsman's full table).
* `bridge/info.version` reports `2.14.3` (the emulated zigbee2mqtt API version).
