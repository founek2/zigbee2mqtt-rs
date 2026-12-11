# zigbee2mqtt API coverage

What zigbee2mqtt-rs implements of zigbee2mqtt's MQTT / WebSocket API (topics below `base_topic`, the
WebSocket at `<frontend.base_url>/api` uses the same topics). "UI" marks the topics the bundled web UI
(windfront 2.15.1) uses.

Status: ✅ implemented · 🟡 partial (see notes) · ❌ not implemented · ➖ not planned

## Requests (`bridge/request/<name>` → `bridge/response/<name>`)

Unsupported requests get an error response (`Request '<name>' is not supported by zigbee2mqtt-rs yet`).

| Request                                   | UI | Status | Notes                                                                                                                                                                                  |
| ----------------------------------------- | -- | ------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `permit_join`                             | ✔  | ✅     | `time` (number, string or object) and `device` (joining through that router only).                                                                                                     |
| `health_check`                            |    | ✅     |                                                                                                                                                                                        |
| `restart`                                 | ✔  | ✅     | Clean shutdown, then the program starts again in the same process.                                                                                                                     |
| `backup`                                  | ✔  | ✅     | Zip of the data directory (base64), like zigbee2mqtt.                                                                                                                                  |
| `coordinator_check`                       |    | ✅     |                                                                                                                                                                                        |
| `options`                                 | ✔  | 🟡     | Merged into `configuration.yaml` (`null` removes a key). `advanced.log_level` and `advanced.last_seen` apply immediately; any other change sets `restart_required` in `bridge/info`. |
| `networkmap`                              | ✔  | ✅     | `raw`, `graphviz` (colors from `map_options.graphviz.colors`) and `plantuml`, with or without routes; the text formats are zigbee2mqtt's.                                             |
| `device/rename`                           | ✔  | ✅     | Including `last` and `homeassistant_rename`.                                                                                                                                           |
| `device/remove`                           | ✔  | ✅     | `block` adds the device to `blocklist`; `passlist` / `blocklist` are enforced on join (Green Power devices included, unlike zigbee2mqtt) and at start. `clear_cache` is accepted (the device is always forgotten).                        |
| `device/options`                          | ✔  | ✅     |                                                                                                                                                                                        |
| `device/interview`                        | ✔  | ✅     |                                                                                                                                                                                        |
| `device/configure`                        | ✔  | ✅     |                                                                                                                                                                                        |
| `device/generate_external_definition`     | ✔  | ✅     | Returns a zigbee2mqtt-rs Rhai script instead of a JavaScript converter.                                                                                                                |
| `device/ota_update/check` (`/downgrade`)  | ✔  | ✅     |                                                                                                                                                                                        |
| `device/ota_update/update` (`/downgrade`) | ✔  | ✅     |                                                                                                                                                                                        |
| `device/ota_update/update/abort`          | ✔  | ✅     |                                                                                                                                                                                        |
| `device/ota_update/schedule` (`/downgrade`), `unschedule` | ✔ | ✅ | Runs on the device's next image request; kept in `database.db` (`scheduledOta`) until an update succeeds. |
| `device/bind` | ✔ | 🟡 | To a device endpoint, the coordinator or a group (name, ID or `default_bind_group`). Reporting on the target is not set up after binding (zigbee2mqtt does). |
| `device/unbind`                           | ✔  | 🟡     | Like `bind`. Unbinding from the coordinator disables the configured reportings of the cluster unless `skip_disable_reporting`.                                                        |
| `device/binds/clear`                      | ✔  | ✅     | ZDO Clear_All_Bindings_req (Zigbee R23, few devices support it).                                                                                                                       |
| `device/reporting/configure`              | ✔  | ✅     | Binds the cluster to the coordinator first, like zigbee2mqtt. Also as `device/configure_reporting`, zigbee2mqtt's older name.                                                          |
| `device/reporting/read`                   | ✔  | ✅     | Updates `configured_reportings` from the device's answer. The response decoding is unit tested only (the simulator does not answer it).                                               |
| `group/add` | ✔ | ✅ | Name or `{friendly_name, id?}`; the lowest free ID unless one is given. Names are unique across devices and groups. |
| `group/remove` | ✔ | ✅ | The members leave the group first (genGroups `remove`), `force` skips that. |
| `group/rename` | ✔ | ✅ | Including `homeassistant_rename` (the group's Home Assistant configs are cleared first). |
| `group/options` | ✔ | ✅ |  |
| `group/members/add` | ✔ | ✅ | genGroups `add`; already being a member counts as success. `skip_disable_reporting` is ignored. |
| `group/members/remove` | ✔ | ✅ | genGroups `remove`; not being a member counts as success. |
| `touchlink/scan`                          | ✔  | ➖     |                                                                                                                                                                                        |
| `touchlink/identify`                      | ✔  | ➖     |                                                                                                                                                                                        |
| `touchlink/factory_reset`                 | ✔  | ➖     |                                                                                                                                                                                        |
| `group/members/remove_all` |    | ✅ | genGroups `removeAll` on one endpoint (not used by the UI). |
| `action`                                  | ✔  | 🟡     | `raw` ZCL frames (herdsman `sendRaw`) to an endpoint or a group, global commands `read`, `write`, `writeUndiv`, `writeNoRsp`, `configReport`, `readReportConfig`; the response is herdsman's `ZclPayload`. Not supported: raw ZDO requests, broadcasts, inter-PAN frames, custom `timeout`, and `philips_hue_factory_reset` (needs Touchlink). |
| `install_code/add`                        | ✔  | ✅     | EmberZNet and Z-Stack (zigbee-sim only accepts hashed Z-Stack keys, so the Z-Stack path is not simulator tested).                                                                      |
| `extension/save`, `extension/remove`      | ✔  | ➖     | JavaScript extensions; `bridge/extensions` is always `[]`.                                                                                                                             |
| `converter/save`, `converter/remove`      | ✔  | ➖     | JavaScript converters; `bridge/converters` is always `[]`. Own Rhai definitions go into `--external-devices`.                                                                         |

## Device topics

| Topic                                                       | UI | Status | Notes                                                                                         |
| ----------------------------------------------------------- | -- | ------ | --------------------------------------------------------------------------------------------- |
| `<device>/set`, `<device>/set/<attr>`, `<device>/<ep>/set`  | ✔  | ✅     |                                                                                               |
| `read`, `write`, `command`, `zclcommand`, `reset` keys of `<device>/set` | ✔ | ✅ | herdsman-converters' generic converters ahead of every definition's own (Dev console). Commands are encoded from herdsman's cluster table; `read` logs `zhc:tz: Read result of ..` and publishes it as `state_property`. `zclcommand` sends cluster specific commands only. |
| `scene_store`, `scene_recall`, `scene_add`, `scene_remove`, `scene_remove_all`, `scene_rename` keys of `<device>/set` and `<group>/set` | ✔ | ✅ | herdsman-converters' scene converters: genScenes commands with the device's status checked, scenes kept in the endpoints' `meta.scenes` of `database.db` (a group: in each member endpoint's), listed as `scenes` in `bridge/devices` / `bridge/groups`, a recalled scene restores the state (a group: each member's, when optimistic). Their success is not logged (`Successfully stored scene`). |
| `<device>/get`, `<device>/get/<attr>`, `<device>/<ep>/get`  | ✔  | ✅     |                                                                                               |
| `<device>` (state)                                          | ✔  | ✅     | Cached state, retained per device `retain`.                                                   |
| `<device>/availability`                                     | ✔  | ✅     |                                                                                               |
| `<group>/set`, `<group>/get`, `<group>` (state) | ✔ | 🟡 | Converted by the first member whose definition handles the key, sent as one multicast frame. Optimistic state like zigbee2mqtt's groups extension (`optimistic`, `off_state`; members take the group's state, brightness, color, color temperature and color mode). Device specific steps of converters (timers, database changes) are skipped for groups. |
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
| `bridge/state`       | ✔  | ✅     |                                                                                                                             |
| `bridge/info`        | ✔  | ✅     | `os.node_version` is the Rust compiler's version (`rustc 1.x.y`); `config_schema` is the zigbee2mqtt schema from `assets/`.  |
| `bridge/devices`     | ✔  | ✅     | Endpoint `name` from the definition's endpoint names (left out for unnamed endpoints, like zigbee2mqtt). |
| `bridge/groups` | ✔ | ✅ | Configured groups with their members and scenes. |
| `bridge/definitions` | ✔ | ✅ | herdsman's cluster table and `ACTIONS` names, plus the custom clusters of the devices. |
| `bridge/extensions`  | ✔  | ➖     | Always `[]`.                                                                                                                |
| `bridge/converters`  | ✔  | ➖     | Always `[]`.                                                                                                                |
| `bridge/logging`     | ✔  | ✅     | Info and above, `<namespace>: <message>` like zigbee2mqtt (`z2m`, or the record's `ns`, e.g. `zhc:tz`). |
| `bridge/event`       | ✔  | ✅     |                                                                                                                             |
| `bridge/health`      | ✔  | 🟡     | Every `health.interval` minutes, retained with QoS 1. Process and OS figures are read from `/proc` (Linux only); MQTT `queued` is always `0`.     |

## Tests

* `tests/websocket_api.rs` runs the binary without a coordinator and checks the requests and topics over the
  WebSocket: responses with `transaction`, `options` (immediate log level, `restart_required`, invalid
  settings rejected), `bridge/health`, `networkmap` (nodes, failed scans, graphviz), and the validation of the
  bind / reporting requests.
* `crates/app/src/sim_tests/` sends bind / unbind (to devices and groups), configure reporting, the LQI /
  routing table requests and group commands (multicast, optimistic state both ways) as real ZNP frames to
  [`zigbee-sim`](https://crates.io/crates/zigbee-sim). The simulator does not implement genGroups, so joining a
  group is checked only up to the device's (error) answer.
* `tests/websocket_api.rs` also covers the group requests and `bridge/groups`.
* Not yet verified on hardware: `networkmap`, bind / unbind, `binds/clear`, `reporting/read`, groups (EmberZNet
  multicast is not covered by any test).
