---
description: "How compatible zigbee2mqtt-rs is with zigbee2mqtt: MQTT, WebSocket and web UI, configuration.yaml, database.db, Home Assistant and devices."
---

# Compatibility with zigbee2mqtt

zigbee2mqtt-rs is meant as a drop-in replacement for zigbee2mqtt 2.14.4. It publishes the same MQTT topics and
payloads, serves the same web UI, and reads and writes zigbee2mqtt's files, so you can switch in both directions.
Devices behave as with zigbee-herdsman-converters 26.139.0.

## At a glance

| Area | | Notes |
|---|---|---|
| MQTT topics and payloads | ✅ | the same, `bridge/info` reports version `2.14.4` |
| Web UI | ✅ | zigbee2mqtt's (windfront 2.15.5), served as it is |
| Bridge API (MQTT and WebSocket) | ✅ | almost every request, see the [API reference](api.md) |
| `configuration.yaml` | ✅ | the same format, a few [differences](#configuration) |
| `database.db`, `coordinator_backup.json` | ✅ | the same formats; an existing network is resumed |
| Devices | ✅ | ported from zigbee-herdsman-converters (devices zigbee2mqtt doesn't have are marked); a [device's page](../devices/index.md) tells what is left out and whether it was tried on hardware |
| Devices without a definition | ✅ | a definition is generated from their clusters |
| Groups and scenes | ✅ | |
| Availability | ✅ | |
| [Home Assistant](../guide/home-assistant.md) | ✅ | the same entities and IDs |
| [OTA updates](../guide/ota.md) | ✅ | tested against a simulated device only |
| Green Power devices | ✅ | not tested on hardware |
| External converters | 🟡 | Rhai scripts instead of JavaScript, see [Support new devices](../device-support/support-new-devices.md) |
| External extensions (JavaScript) | ❌ | `bridge/extensions` is always empty |
| Touchlink | ✅ | scan, identify, factory reset, the `philips_hue_factory_reset` action and raw inter-PAN frames on EmberZNet and Z-Stack; not tested on hardware |

## Coordinators

| Adapter | Tested |
|---|---|
| EmberZNet (`ember`) | on hardware: Sonoff ZBDongle-E with EmberZNet 7.4.1 to 9.1.x |
| Z-Stack (`zstack`) | on hardware: Sonoff ZBDongle-P with Z-Stack 3.x.0 2.7.1.20250321 (bring-up, network parameters, endpoint registration, permit join and a real device joining, closing the join window); commands against a simulator only; CC2531 (Z-Stack 1.2) isn't supported |
| deCONZ (`deconz`) | against a simulator only |

::: details Known differences per adapter
* **Z-Stack:** when a frame isn't confirmed or answered, zigbee2mqtt-rs retries and pauses like zigbee-herdsman
  but skips its route discovery, network address check and association table rewrite. ZDO requests use
  `ZDO_SEND_DATA`, which current Z-Stack 3.x.0 builds implement (older firmware hasn't been checked).
* **deCONZ:** as in zigbee-herdsman, no transmit power setting, no leave notifications, no device list in the
  backup, and `deconz_options.json` isn't read. Unlike zigbee-herdsman, a lost port stops the program (its
  supervisor restarts it), and the backup holds the current frame counter.
* **All:** per-device link keys aren't in the backup (zigbee-herdsman leaves them out by default too).
:::

How to set up each one: [Coordinators](../guide/coordinators.md).

## Configuration

`configuration.yaml` has zigbee2mqtt's format; every setting, and the ones that are read but have no effect, are in
the [Settings reference](settings.md). Where zigbee2mqtt-rs behaves differently:

* Defaults: logs go to the console only (zigbee2mqtt: console and file), and `ota.disable_automatic_update_check`
  is `true`. Log lines have the console's format, not zigbee2mqtt's.
* The namespace of a log line (in `bridge/logging`, the web UI's logs and syslog) is the module that wrote it,
  such as `z2m::transport::mqtt`, not zigbee2mqtt's (`z2m:mqtt`, `zh:ember`, ..). `advanced.log_namespaced_levels`
  takes these names; one zigbee2mqtt-rs doesn't have is logged as a warning and ignored.
* Settings of zigbee2mqtt-rs only: `mqtt.enabled` (run without a broker), `frontend.package_dir`,
  `advanced.cache_state_save_interval`, `advanced.log_syslog.facility`.
* `ZIGBEE2MQTT_CONFIG_*` variables are never written to `configuration.yaml` (removing a variable brings back the
  file's value), an invalid number is an error instead of `NaN`, and a variable for a setting zigbee2mqtt-rs doesn't
  use is logged and ignored. A setting a variable sets can't be changed through `bridge/request/options` (the web UI
  gets an error naming the variable).
* A setting that needs a restart asks for one only when its value changed. zigbee2mqtt asks on every save of a
  settings tab that contains one, as the web UI sends the whole tab.
* `bridge/info` reports the settings in effect: variables applied, and unsupported settings with the value
  zigbee2mqtt-rs uses (`advanced.log_console_json: false`).
* `passlist` / `blocklist` also apply to Green Power devices: zigbee2mqtt lets a blocked or unlisted Green Power
  device join (zigbee-herdsman creates it on its commissioning frame without asking the join filter); zigbee2mqtt-rs
  ignores its commissioning.
* Availability: changed settings apply to the next check (zigbee2mqtt reads them the same way, yet asks for a
  restart).
* A changed `debounce` or `throttle` device option applies from the device's next message. zigbee2mqtt keeps
  the first value until a restart (it asks for one).
* MQTT: `server_name` changes the name the broker's certificate is checked against, not the SNI (always the host).
  MQTT 3.1 (`version: 3`) isn't supported.
* Syslog: TLS isn't supported, messages are dropped (not queued) while a TCP connection is down, and RFC 5424
  timestamps are UTC.

## Other differences

* After each connection to the MQTT broker, publishing starts when the retained messages of the subscriptions have
  come in: when none has come for 0.2 s, or after 5 s. zigbee2mqtt publishes right away.
* Device definitions can't override Home Assistant discovery payloads (zigbee-herdsman-converters'
  `meta.overrideHaDiscoveryPayload`).
* Like zigbee-herdsman, a partly failed interview of a Lumi end device or a Tuya `TS*` / `_TZ*` device counts as
  successful. Configure steps that fail are logged, and the device is still marked configured.
* Attribute values a device reports or answers are checked as zigbee-herdsman checks them: a value outside the
  attribute's limits is left out, and a value meaning "invalid" (such as 0x8000 from a temperature sensor without
  its probe) is `NaN`, which device scripts compute with as zigbee2mqtt's converters do. Most built-in converters
  leave such a property out, where some of zigbee-herdsman-converters' older converters publish it as `null`
  (`{"temperature": null}`).
* Green Power follows zigbee-herdsman: commissioning (also with `permit_join`), decommissioning, channel requests
  and encrypted frames (the MIC isn't checked, as in zigbee-herdsman).

## How it is checked

::: details Tests that compare with zigbee2mqtt
Most comparisons run zigbee2mqtt's own code on the same input and expect identical output:

* Every device definition ported from zigbee-herdsman-converters 26.139.0 produces the same exposes and options; converters
  have tests with values taken from zigbee-herdsman-converters.
* `bridge/info`, `bridge/devices`, `bridge/groups` and `bridge/definitions` match zigbee2mqtt's for the same
  `configuration.yaml` and `database.db`.
* Home Assistant discovery is identical to zigbee2mqtt's for every bundled device, the bridge and groups. It hasn't
  been tried with a live Home Assistant yet.
* End-to-end tests start the program and use the WebSocket API like the web UI does
  ([API reference](api.md#tests)).
* The program and its adapters run against a
  [simulated coordinator](https://github.com/founek2/zigbee2mqtt-rs/tree/main/crates/sim) that speaks real EZSP,
  Z-Stack and deCONZ bytes and has simulated devices behind it: starting, resuming and restoring a network, backups,
  devices that join (also with an install code), report, sleep, lose power and rejoin, groups, bindings, Tuya
  datapoints and OTA updates. Touchlink and Green Power aren't simulated.
:::
