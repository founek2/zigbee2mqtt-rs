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
* **EmberZNet:** `stack_config.json` in the data directory isn't read. The coordinator keeps its manufacturer
  code while a Lumi (Aqara) device joins; zigbee-herdsman reports Lumi's code to these devices, which may
  otherwise lack features. A frame the coordinator doesn't acknowledge is resent when ASH's acknowledgement
  timer runs out, also while nothing else arrives (zigbee-herdsman looks at the timer only when it sends or
  receives something, so a frame lost while all is quiet costs it a restart of the adapter 14.4 seconds later).
* **Z-Stack:** when a frame isn't confirmed or answered, zigbee2mqtt-rs retries and pauses like zigbee-herdsman
  but skips its route discovery, network address check and association table rewrite. ZDO requests use
  `ZDO_SEND_DATA`, which current Z-Stack 3.x.0 builds implement (older firmware hasn't been checked). No route
  is discovered when an end device announces itself, a router's new network address isn't taken from the
  coordinator's concentrator indication (it is learned from the router's next announce), and a message too
  large for one frame is dropped (zigbee-herdsman fetches it with `AF_DATA_RETRIEVE`).
* **deCONZ:** as in zigbee-herdsman, no transmit power setting, no leave notifications, no device list in the
  backup, and `deconz_options.json` isn't read. Unlike zigbee-herdsman, a lost port stops the program (its
  supervisor restarts it), and the backup holds the current frame counter.
* **EmberZNet and Z-Stack:** a changed `advanced.channel` is broadcast to the devices that are awake.
  zigbee-herdsman broadcasts it to all devices, so that routers pass it on to their sleeping children; here a
  battery device can take longer to follow.
* **All:** connecting to a `tcp://` port gives up after 10 seconds (zigbee-herdsman waits as long as the
  system does, about two minutes), and a connection whose data stays unacknowledged for 20 seconds counts as
  lost, so the program stops and its supervisor restarts it.
* **All:** per-device link keys aren't in the backup. zigbee-herdsman leaves them out for EmberZNet too, but
  writes and restores them for Z-Stack. A `coordinator_backup.json` written by zigbee2mqtt loses them with the
  first backup zigbee2mqtt-rs writes (keep a copy if you may go back), and a Z-Stack network restored onto
  another stick comes without them and without the coordinator's list of children.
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
  MQTT 3.1 (`version: 3`) isn't supported. `mqtt.server` is an `mqtt://` or `mqtts://` address (also `tcp://`,
  `ssl://`, `tls://`): WebSocket addresses (`ws://`, `wss://`), `user:password@` in the address and an IPv6
  address in brackets aren't supported. With MQTT 3.1.1, `keepalive: 0` sends no keepalive (zigbee2mqtt: one
  every 60 seconds).
* A broker that can't be reached or refuses the login at start doesn't stop zigbee2mqtt-rs: it starts and tries
  again every 5 seconds (zigbee2mqtt exits). After every reconnect the retained messages are published again;
  zigbee2mqtt does that only when the broker has lost them.
* The device and group options `filtered_attributes`, `filtered_cache` and `filtered_optimistic` have no effect:
  every attribute is published and cached.
* `frontend.host` can't be the path of a Unix socket.
* Syslog: TLS isn't supported, messages are dropped (not queued) while a TCP connection is down, and RFC 5424
  timestamps are UTC.

Starting and stopping:

* There is no onboarding page: without a `configuration.yaml` zigbee2mqtt-rs exits with an error. The
  `Z2M_ONBOARD_*` and `Z2M_WATCHDOG` variables have no effect; let a supervisor restart the program.
* The settings are checked at start and in `bridge/request/options` against zigbee2mqtt's schema, with ajv's
  messages. The differences: `mqtt.server` isn't required when `mqtt.enabled` is `false`, the keys of
  `advanced.log_namespaced_levels` aren't checked (they are zigbee2mqtt-rs's module paths), `availability` and
  `frontend` may still be `true` / `false`, and the errors within one section come in the order of the settings
  reference rather than the schema's.
* A line of `database.db` that can't be read stops the start with the file and line number. zigbee-herdsman
  skips the line.
* A lost coordinator ends the program with exit code 1 (zigbee2mqtt: 2).

## Other differences

* Like zigbee-herdsman, a partly failed interview of a Lumi end device or a Tuya `TS*` / `_TZ*` device counts as
  successful. As in zigbee2mqtt, a device is marked configured only when every configure step succeeded.
* Attribute values a device reports or answers are checked as zigbee-herdsman checks them: a value outside the
  attribute's limits is left out, and a value meaning "invalid" (such as 0x8000 from a temperature sensor without
  its probe) is `NaN`, which device scripts compute with as zigbee2mqtt's converters do. Most built-in converters
  leave such a property out, where some of zigbee-herdsman-converters' older converters publish it as `null`
  (`{"temperature": null}`).
* A thermostat's `setpoint_change_source_timestamp` that is no time (beyond the range of a date) is left out, with
  a warning in the log. zigbee2mqtt publishes it as `NaN-NaN-NaNTNaN:NaN:NaN-NaN:NaN`. Sent as a 64-bit integer,
  it is published as a date; zigbee2mqtt can't use that value and publishes none of the thermostat's values of
  that message.
* A delay longer than about 24.8 days (`health.interval`, a device's `debounce` or `throttle`) is that maximum.
  zigbee2mqtt (Node's `setTimeout`) runs it after 1 ms.
* Green Power follows zigbee-herdsman: commissioning (also with `permit_join`), decommissioning, channel requests
  and encrypted frames (the MIC isn't checked, as in zigbee-herdsman).

Commands and state:

* With Home Assistant enabled, zigbee2mqtt leaves `state` out of a `set` that changes the color or color
  temperature of a light that is on (Home Assistant always sends it). zigbee2mqtt-rs sends the On command as
  well.
* The keys of a `set` are applied in the order of the payload, with `state` and `brightness` moved to the back
  for `OFF` and to the front otherwise. zigbee2mqtt moves them the same way, but its sort also changes the order
  of the other keys (`{"state": "ON", "brightness": 5}` is applied as brightness, then state). It shows only on
  devices with a separate converter per key.
* A `set` payload that is plain text becomes the `state`. zigbee2mqtt takes only `on`, `off`, `toggle`, `open`,
  `close`, `stop`, `lock` and `unlock` and logs anything else as invalid.
* `last_seen` as `ISO_8601_local` has milliseconds (`2019-03-01T16:32:45.941+01:00`); zigbee2mqtt's has none.
* `last_seen` isn't updated by a device's answers to requests (a write or configure reporting response, a
  default response) or by its read requests, only by its reports and commands.
* A read of several attributes fails only when the device refuses all of them. zigbee-herdsman fails it when
  one is refused.
* After an OTA update the device is configured again but not interviewed again. zigbee2mqtt does both.

Binding:

* When a bound remote sends a command, zigbee2mqtt reads the new state of the lights bound to it (Philips Hue
  and similar bulbs that don't report). zigbee2mqtt-rs doesn't, so their state stays as it was until they
  report or are read.
* zigbee2mqtt sets up reporting on a device that is added to a bound group and turns reporting off when a bind
  or group membership no longer needs it. zigbee2mqtt-rs changes reporting only through the requests in the
  [API reference](api.md).

The network:

* A message from a network address that belongs to no known device is dropped. zigbee-herdsman asks that
  address for its IEEE address and updates the device. A device whose address changed is therefore recognised
  again only when it announces itself (power cycle, rejoin).
* A group message that a Lumi router repeats for another Xiaomi device is taken as the router's own.
  zigbee-herdsman assigns it to the device it came from.

::: details Protocol details
* The IAS zone enroll response has a new sequence number (zigbee-herdsman: the request's).
* A default response carries the manufacturer code of the frame it answers (zigbee-herdsman: the cluster's), and
  a read response is sent from the coordinator's endpoint 1 unless the definition says otherwise
  (zigbee-herdsman: from the endpoint the request was sent to).
* Malformed attribute values: a string longer than the rest of the frame is dropped with the attributes after
  it (zigbee-herdsman: cut to what is there), and so is an attribute of an unknown type. A frame that ends in
  the middle of a value still delivers the attributes before it (zigbee-herdsman: none).
* Attributes of the types time of day and date are numbers, not zigbee-herdsman's objects (`{hours, minutes,
  ..}`, `{year, month, ..}`).
:::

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
