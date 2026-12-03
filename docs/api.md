# zigbee2mqtt API coverage

What zigbee2mqtt-rs implements of zigbee2mqtt's MQTT / WebSocket API (topics below `base_topic`, the
WebSocket at `<frontend.base_url>/api` uses the same topics). "UI" marks the topics the bundled web UI
(windfront 2.15.1) uses.

Status: ✅ implemented · 🟡 partial (see notes) · ❌ not implemented · ➖ not planned

## Requests (`bridge/request/<name>` → `bridge/response/<name>`)

Unsupported requests get an error response (`Request '<name>' is not supported by zigbee2mqtt-rs yet`).

| Request                                   | UI | Status | Notes                                                                                                                                                                                  |
| ----------------------------------------- | -- | ------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `permit_join`                             | ✔  | ✅     | `time` (number, string or object); joining through a specific router (`device`) is not supported.                                                                                      |
| `health_check`                            |    | ✅     |                                                                                                                                                                                        |
| `restart`                                 | ✔  | ✅     | Clean shutdown, then the program starts again in the same process.                                                                                                                     |
| `backup`                                  | ✔  | ✅     | Zip of the data directory (base64), like zigbee2mqtt.                                                                                                                                  |
| `coordinator_check`                       |    | ✅     |                                                                                                                                                                                        |
| `options`                                 | ✔  | 🟡     | Merged into `configuration.yaml` (`null` removes a key). `advanced.log_level` and `advanced.last_seen` apply immediately; any other change sets `restart_required` in `bridge/info`. |
| `networkmap`                              | ✔  | 🟡     | `raw`, `graphviz` and `plantuml`, with or without routes. The output is simpler than zigbee2mqtt's (no colors from `map_options`).                                                    |
| `device/rename`                           | ✔  | ✅     | Including `last` and `homeassistant_rename`.                                                                                                                                           |
| `device/remove`                           | ✔  | 🟡     | `block` is accepted but does not add the device to `blocklist`.                                                                                                                        |
| `device/options`                          | ✔  | ✅     |                                                                                                                                                                                        |
| `device/interview`                        | ✔  | ✅     |                                                                                                                                                                                        |
| `device/configure`                        | ✔  | ✅     |                                                                                                                                                                                        |
| `device/generate_external_definition`     | ✔  | ✅     | Returns a zigbee2mqtt-rs Rhai script instead of a JavaScript converter.                                                                                                                |
| `device/ota_update/check` (`/downgrade`)  | ✔  | ✅     |                                                                                                                                                                                        |
| `device/ota_update/update` (`/downgrade`) | ✔  | ✅     |                                                                                                                                                                                        |
| `device/ota_update/update/abort`          | ✔  | ✅     |                                                                                                                                                                                        |
| `device/ota_update/schedule` (`/downgrade`), `unschedule` | ✔ | 🟡 | Accepted, but scheduled updates never start (not planned).                                                                                                              |
| `device/bind`                             | ✔  | 🟡     | To a device endpoint or the coordinator; binding to a group is not supported (groups are not implemented). Reporting on the target is not set up after binding (zigbee2mqtt does). |
| `device/unbind`                           | ✔  | 🟡     | Like `bind`. Unbinding from the coordinator disables the configured reportings of the cluster unless `skip_disable_reporting`.                                                        |
| `device/binds/clear`                      | ✔  | ✅     | ZDO Clear_All_Bindings_req (Zigbee R23, few devices support it).                                                                                                                       |
| `device/reporting/configure`              | ✔  | ✅     | Binds the cluster to the coordinator first, like zigbee2mqtt.                                                                                                                          |
| `device/reporting/read`                   | ✔  | ✅     | Updates `configured_reportings` from the device's answer. The response decoding is unit tested only (the simulator does not answer it).                                               |
| `group/add`                               | ✔  | ❌     |                                                                                                                                                                                        |
| `group/remove`                            | ✔  | ❌     |                                                                                                                                                                                        |
| `group/rename`                            | ✔  | ❌     |                                                                                                                                                                                        |
| `group/options`                           | ✔  | ❌     |                                                                                                                                                                                        |
| `group/members/add`                       | ✔  | ❌     |                                                                                                                                                                                        |
| `group/members/remove`                    | ✔  | ❌     |                                                                                                                                                                                        |
| `touchlink/scan`                          | ✔  | ➖     |                                                                                                                                                                                        |
| `touchlink/identify`                      | ✔  | ➖     |                                                                                                                                                                                        |
| `touchlink/factory_reset`                 | ✔  | ➖     |                                                                                                                                                                                        |
| `action`                                  | ✔  | ❌     | Dev console and the Philips Hue factory reset on the Touchlink page.                                                                                                                  |
| `install_code/add`                        | ✔  | ❌     |                                                                                                                                                                                        |
| `extension/save`, `extension/remove`      | ✔  | ➖     | JavaScript extensions; `bridge/extensions` is always `[]`.                                                                                                                             |
| `converter/save`, `converter/remove`      | ✔  | ➖     | JavaScript converters; `bridge/converters` is always `[]`. Own Rhai definitions go into `--external-devices`.                                                                         |

## Device topics

| Topic                                                       | UI | Status | Notes                                                                                         |
| ----------------------------------------------------------- | -- | ------ | --------------------------------------------------------------------------------------------- |
| `<device>/set`, `<device>/set/<attr>`, `<device>/<ep>/set`  | ✔  | ✅     |                                                                                               |
| `<device>/get`, `<device>/get/<attr>`, `<device>/<ep>/get`  | ✔  | ✅     |                                                                                               |
| `<device>` (state)                                          | ✔  | ✅     | Cached state, retained per device `retain`.                                                   |
| `<device>/availability`                                     | ✔  | ✅     |                                                                                               |
| `<group>/set`, `<group>/get`, `<group>` (state)             | ✔  | ❌     | Groups are not implemented.                                                                   |

## Published bridge topics

| Topic                | UI | Status | Notes                                                                                                                       |
| -------------------- | -- | ------ | --------------------------------------------------------------------------------------------------------------------------- |
| `bridge/state`       | ✔  | ✅     |                                                                                                                             |
| `bridge/info`        | ✔  | 🟡     | `os.node_version` is `n/a`; `config_schema` is the zigbee2mqtt schema from `assets/`.                                        |
| `bridge/devices`     | ✔  | 🟡     | Endpoint `scenes` is always `[]`, endpoint `name` is `null`.                                                                 |
| `bridge/groups`      | ✔  | 🟡     | Always `[]` (groups are not implemented).                                                                                    |
| `bridge/definitions` | ✔  | 🟡     | Only the cluster subset known to zigbee2mqtt-rs (zigbee2mqtt publishes herdsman's full table).                               |
| `bridge/extensions`  | ✔  | ➖     | Always `[]`.                                                                                                                |
| `bridge/converters`  | ✔  | ➖     | Always `[]`.                                                                                                                |
| `bridge/logging`     | ✔  | ✅     | Info and above.                                                                                                             |
| `bridge/event`       | ✔  | ✅     |                                                                                                                             |
| `bridge/health`      | ✔  | 🟡     | Every `health.interval` minutes. Process and OS figures are read from `/proc` (Linux only); MQTT `queued` is always `0`.     |

## Tests

* `tests/websocket_api.rs` runs the binary without a coordinator and checks the requests and topics over the
  WebSocket: responses with `transaction`, `options` (immediate log level, `restart_required`, invalid
  settings rejected), `bridge/health`, `networkmap` (nodes, failed scans, graphviz), and the validation of the
  bind / reporting requests.
* `src/adapter/znp/sim_tests.rs` sends bind / unbind, configure reporting and the LQI / routing table requests
  as real ZNP frames to [`zigbee-sim`](https://crates.io/crates/zigbee-sim).
* Not yet verified on hardware: `networkmap`, bind / unbind, `binds/clear`, `reporting/read`.
