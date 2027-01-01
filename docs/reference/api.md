---
description: "Which topics and bridge requests of zigbee2mqtt's MQTT and WebSocket API zigbee2mqtt-rs implements, and which the bundled web UI uses."
---

# zigbee2mqtt API coverage

What zigbee2mqtt-rs implements of zigbee2mqtt's MQTT / WebSocket API (topics below `base_topic`, the
WebSocket at `<frontend.base_url>/api` uses the same topics). "UI" marks the topics the bundled web UI
(windfront 2.15.5) uses.

Status: ✅ implemented · 🟡 partial (see notes) · ❌ not implemented · ➖ not planned

## Requests (`bridge/request/<name>` → `bridge/response/<name>`)

A request zigbee2mqtt has and zigbee2mqtt-rs doesn't support gets an error response (`Request '<name>' is not supported by zigbee2mqtt-rs yet`). A name zigbee2mqtt doesn't know gets no response, as in zigbee2mqtt.

| Request                                   | UI | Status | Notes                                                                                                                                                                                  |
| ----------------------------------------- | -- | ------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `permit_join`                             | ✔  | ✅     | `time` (number, string or object) and `device` (joining through that router only). A `time` above 254 opens joining for 254 seconds (zigbee2mqtt answers with an error), one that isn't a whole number is `Invalid payload` (zigbee2mqtt takes its integer part). The name `coordinator` isn't accepted as `device`. |
| `health_check`                            |    | ✅     |                                                                                                                                                                                        |
| `restart`                                 | ✔  | ✅     | Clean shutdown, then the program starts again in the same process.                                                                                                                     |
| `backup`                                  | ✔  | ✅     | Zip of the data directory (base64), like zigbee2mqtt.                                                                                                                                  |
| `coordinator_check`                       |    | ✅     |                                                                                                                                                                                        |
| `options`                                 | ✔  | 🟡     | Merged into `configuration.yaml` (`null` removes a key). `advanced.log_level` and `advanced.last_seen` apply immediately; any other change sets `restart_required` in `bridge/info`. |
| `networkmap`                              | ✔  | ✅     | `raw`, `graphviz` (colors from `map_options.graphviz.colors`) and `plantuml`, with or without routes; the text formats are zigbee2mqtt's. In the `raw` format a link lacks `deviceType`, `rxOnWhenIdle` and `permitJoining`, a route has `destinationAddress`, `status` and `nextHop` only, and the response always has `routes` (zigbee2mqtt echoes the request's, if any). |
| `device/rename`                           | ✔  | ✅     | Including `last` and `homeassistant_rename`.                                                                                                                                           |
| `device/remove`                           | ✔  | ✅     | `block` adds the device to `blocklist`; `passlist` / `blocklist` are enforced on join (Green Power devices included, unlike zigbee2mqtt) and at start. `clear_cache` is accepted (the device is always forgotten).                        |
| `device/options`                          | ✔  | ✅     | `from` and `to` hold the device's options without `retain`, `description` and `disabled` (zigbee2mqtt: every option but the name). `homeassistant: null` removes the key; zigbee2mqtt stores `null`, which turns discovery off for the device (write it in `configuration.yaml` instead). Values are checked against the settings' types (zigbee2mqtt stores any value), and an option the device doesn't have isn't logged as a warning. |
| `device/interview`                        | ✔  | ✅     |                                                                                                                                                                                        |
| `device/configure`                        | ✔  | ✅     |                                                                                                                                                                                        |
| `device/generate_external_definition`     | ✔  | ✅     | Returns a zigbee2mqtt-rs Rhai script instead of a JavaScript converter.                                                                                                                |
| `device/ota_update/check` (`/downgrade`)  | ✔  | ✅     | `source` and `release_notes` are `null` when unknown (zigbee2mqtt leaves the keys out). |
| `device/ota_update/update` (`/downgrade`) | ✔  | ✅     |                                                                                                                                                                                        |
| `device/ota_update/update/abort`          | ✔  | ✅     |                                                                                                                                                                                        |
| `device/ota_update/schedule` (`/downgrade`), `unschedule` | ✔ | ✅ | Runs on the device's next image request; kept in `database.db` (`scheduledOta`) until an update succeeds. `unschedule` deletes an uploaded image, but unlike zigbee2mqtt never a file outside `<data>/ota`. |
| `device/bind` | ✔ | 🟡 | To a device endpoint, the coordinator or a group (name, ID or `default_bind_group`). Reporting on the target is not set up after binding (zigbee2mqtt does). A number as `to` is a group ID, configured or not (zigbee2mqtt: `Target device or group '5' does not exist` for an unknown one). A missing endpoint is `Device '<name>' does not have endpoint '<ep>'` (zigbee2mqtt: `Source device ..` / `Target device ..`). |
| `device/unbind`                           | ✔  | 🟡     | Like `bind`. Unbinding from the coordinator disables the configured reportings of the cluster unless `skip_disable_reporting`. zigbee2mqtt leaves the reportings alone there, and after unbinding from a device or group turns off the target's reportings that nothing needs any more, which zigbee2mqtt-rs doesn't. |
| `device/binds/clear`                      | ✔  | ✅     | ZDO Clear_All_Bindings_req (Zigbee R23, few devices support it).                                                                                                                       |
| `device/reporting/configure`              | ✔  | ✅     | Binds the cluster to the coordinator first, like zigbee2mqtt. Also as `device/configure_reporting`, zigbee2mqtt's older name.                                                          |
| `device/reporting/read`                   | ✔  | ✅     | Updates `configured_reportings` from the device's answer. A reporting the device no longer has isn't removed from `configured_reportings` (zigbee2mqtt removes it). |
| `group/add` | ✔ | ✅ | Name or `{friendly_name, id?}`; the lowest free ID unless one is given. A name (also the new one of `device/rename` and `group/rename`) can't be the name, address or ID of a device or group. |
| `group/remove` | ✔ | ✅ | The members leave the group first (genGroups `remove`), `force` skips that. |
| `group/rename` | ✔ | ✅ | Including `homeassistant_rename` (the group's Home Assistant configs are cleared first). |
| `group/options` | ✔ | ✅ | `from` and `to` include `friendly_name` (zigbee2mqtt leaves it out). |
| `group/members/add` | ✔ | ✅ | genGroups `add`; already being a member counts as success. `skip_disable_reporting` is ignored. The response has `endpoint` only when the request gave one (zigbee2mqtt: `"default"`), and an error isn't wrapped in zigbee2mqtt's `Failed to add to group (..)`. |
| `group/members/remove` | ✔ | ✅ | genGroups `remove`; not being a member counts as success. Response and error text as for `group/members/add`. |
| `touchlink/scan` | ✔ | ✅ | EmberZNet and Z-Stack, as zigbee-herdsman does it (deCONZ answers `not supported`, like zigbee2mqtt). Not tested on hardware: the simulators don't speak inter-PAN. While an operation runs, other frames and permit join are refused, as in zigbee2mqtt. |
| `touchlink/identify` | ✔ | ✅ | Like `touchlink/scan`. |
| `touchlink/factory_reset` | ✔ | ✅ | Like `touchlink/scan`; without `ieee_address` and `channel` the first device that answers a scan is reset. |
| `group/members/remove_all` |    | ✅ | genGroups `removeAll` on one endpoint (not used by the UI). |
| `action`                                  | ✔  | 🟡     | `raw` ZCL frames (herdsman `sendRaw`) to an endpoint or a group, global commands `read`, `write`, `writeUndiv`, `writeNoRsp`, `configReport`, `readReportConfig`; the response is herdsman's `ZclPayload`. `interpan` frames on EmberZNet and Z-Stack (to `ieee_address`, or broadcast with the response waited for `timeout`; the reply is the EmberZNet adapter's `ZclPayload`, from the IEEE address); like herdsman they go out on the channel the radio is on. `philips_hue_factory_reset` on EmberZNet and Z-Stack (like `touchlink/scan`; the response comes once the network's channel is restored). Not supported: raw ZDO requests, broadcasts, custom `timeout` of frames to the network. |
| `install_code/add`                        | ✔  | ✅     | EmberZNet, Z-Stack and deCONZ.                                                                     |
| `extension/save`, `extension/remove`      | ✔  | ➖     | JavaScript extensions; `bridge/extensions` is always `[]`.                                                                                                                             |
| `converter/save`, `converter/remove`      | ✔  | ✅     | Rhai device definitions in the external definitions directory ([Support new devices](../device-support/support-new-devices.md)): checked before they are written (zigbee2mqtt writes an invalid converter too), then every device gets its definition again and `bridge/devices` / `bridge/definitions` are published. A `.js` / `.mjs` / `.cjs` name (the frontend's editor) is saved as `.rhai`. Not with `advanced.enable_external_js: false`. |

## Device topics

| Topic                                                       | UI | Status | Notes                                                                                         |
| ----------------------------------------------------------- | -- | ------ | --------------------------------------------------------------------------------------------- |
| `<device>/set`, `<device>/set/<attr>`, `<device>/<ep>/set`  | ✔  | ✅     | Plain text payloads and the order of the keys: [Compatibility](compatibility.md#other-differences). |
| `read`, `write`, `command`, `zclcommand`, `reset` keys of `<device>/set` | ✔ | ✅ | herdsman-converters' generic converters ahead of every definition's own (Dev console). Commands are encoded from herdsman's cluster table; `read` logs `zhc:tz: Read result of ..` and publishes it as `state_property`. `zclcommand` sends cluster specific commands only. |
| `scene_store`, `scene_recall`, `scene_add`, `scene_remove`, `scene_remove_all`, `scene_rename` keys of `<device>/set` and `<group>/set` | ✔ | ✅ | herdsman-converters' scene converters: genScenes commands with the device's status checked, scenes kept in the endpoints' `meta.scenes` of `database.db` (a group: in each member endpoint's), listed as `scenes` in `bridge/devices` / `bridge/groups`, a recalled scene restores the state (a group: each member's, when optimistic). Their success is not logged (`Successfully stored scene`). |
| `<device>/get`, `<device>/get/<attr>`, `<device>/<ep>/get`  | ✔  | ✅     |                                                                                               |
| `<device>` (state)                                          | ✔  | ✅     | Cached state, retained per device `retain`.                                                   |
| `<device>/availability`                                     | ✔  | ✅     |                                                                                               |
| `<group>/set`, `<group>/get`, `<group>` (state) | ✔ | 🟡 | Converted by the first member whose definition handles the key, sent as one multicast frame. Optimistic state as zigbee2mqtt's groups extension: a member endpoint's change (`state_<endpoint>` too) goes to its groups, an off or close only once every member is off or closed (unless `off_state: last_member_state`); a group's change goes to each member endpoint, under its endpoint name and with only what its light has (disabled members aside), and to the members' other groups (`optimistic: false` leaves a group out). Device specific steps of converters (timers, database changes) are skipped for groups. |
| `<group>/availability` | ✔ | ✅ | Online while a member device is, published when availability is enabled for all members. |

## Published bridge topics

`bridge/devices`, `bridge/groups`, `bridge/definitions` and `bridge/info` are full, retained snapshots,
published by zigbee2mqtt on every change. Here changes within 100 ms are published as one snapshot (a fixed
window from the first change, so a steady stream of changes still publishes every 100 ms). zigbee2mqtt's order
is kept: the snapshots a change affects are published before the related `bridge/event` (join, announce,
interview, leave) and before the `bridge/response` of the request that made the change, and the pending ones
before `bridge/state` goes offline at shutdown.

| Topic                | UI | Status | Notes                                                                                                                       |
| -------------------- | -- | ------ | --------------------------------------------------------------------------------------------------------------------------- |
| `bridge/state`       | ✔  | ✅     | `online` is published with QoS 0 (zigbee2mqtt: QoS 1). |
| `bridge/info`        | ✔  | ✅     | `os.node_version` is the Rust compiler's version (`rustc 1.x.y`); `config_schema` is the zigbee2mqtt schema from `assets/`. `os.version` is the operating system's name (`linux`; zigbee2mqtt: the kernel's version, release and architecture), `mqtt.server` is as configured (zigbee2mqtt: normalised to `protocol://host:port`), `coordinator.meta` has `revision` only, and `zigbee_herdsman.version` / `zigbee_herdsman_converters.version` are `rust` / `rhai`. |
| `bridge/devices`     | ✔  | ✅     | Endpoint `name` from the definition's endpoint names (left out for unnamed endpoints, like zigbee2mqtt). |
| `bridge/groups` | ✔ | ✅ | Configured groups with their members and scenes. |
| `bridge/definitions` | ✔ | ✅ | herdsman's cluster table and `ACTIONS` names, plus the custom clusters of the devices. |
| `bridge/extensions`  | ✔  | ➖     | Always `[]`.                                                                                                                |
| `bridge/converters`  | ✔  | ✅     | The `*.rhai` scripts of the external definitions directory, `[{name, code}]` (a name may include a subfolder). |
| `bridge/logging`     | ✔  | ✅     | Info and above, `<namespace>: <message>` like zigbee2mqtt (`z2m`, or the record's `ns`, e.g. `zhc:tz`). |
| `bridge/event`       | ✔  | ✅     |                                                                                                                             |
| `bridge/health`      | ✔  | 🟡     | Every `health.interval` minutes (the first time after one interval), retained with QoS 1. Process and OS figures are read from `/proc` (Linux only); MQTT `queued` is always `0`.     |

## Tests

* `tests/websocket_api.rs` runs the binary without a coordinator and checks the requests and topics over the
  WebSocket: responses with `transaction`, `options` (immediate log level, `restart_required`, invalid
  settings rejected), and the validation of the bind / reporting requests.
* `crates/app/src/sim_tests/` sends bind / unbind (to devices and groups), configure reporting, the LQI /
  routing table requests and group commands (multicast, optimistic state both ways) as real ZNP frames to the
  [simulated coordinator](https://github.com/founek2/zigbee2mqtt-rs/tree/main/crates/sim).
* `tests/simulated_devices.rs` runs the binary on that simulator, over TCP, and drives it through the WebSocket:
  a lamp on each coordinator family (pairing, binding, configuring and reading reporting, `set`, a change at the
  lamp, removal), groups and bindings, sensors and Tuya datapoints, a sleeping device, availability, the network
  map, restarts and the check for an OTA update.
* `crates/transport/src/mqtt/tests.rs` connects the MQTT transport to a broker in the test: requests and publishes,
  an outage, a broker that starts late, and the shutdown.
* `tests/websocket_api.rs` also covers the group requests and `bridge/groups`.
* Not yet verified on hardware: `networkmap`, bind / unbind, `binds/clear`, `reporting/read`, groups.
