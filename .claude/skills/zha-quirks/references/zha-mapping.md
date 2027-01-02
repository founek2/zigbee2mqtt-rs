# ZHA quirk → Rhai

For a device only ZHA has (SKILL.md, section 3). The Rhai API is the migrate-converter skill's
`references/rhai-api.md`; this file says which of its pieces a quirk construct becomes. The result
follows zigbee2mqtt's conventions (`own-definitions.md`, section 2), not ZHA's: names, units and
values as zigbee2mqtt would publish them.

## 1. The definition

| Quirk | Rhai |
|---|---|
| `QuirkBuilder("<manufacturer>", "<model>")`, `.applies_to(..)` / `.also_applies_to(..)` | `zigbee_model: ["<model>"]` when the model ID alone identifies it (a part number, a name of its own); `fingerprint: [#{ model_id, manufacturer_name }, ..]` when ZHA lists manufacturers (Tuya: always) or the model ID is common words or a short number (`Smart Dimmable Light`, `555853`: `coverage.js --check` refuses those as a `zigbee_model`) |
| v1 `signature` (`models_info`, `endpoints`) | the same fingerprint; endpoints in it only when the quirk needs them to tell devices apart (a `_filter` in `dump`'s filters is the signature match) |
| `.filter(..)`, `firmware_version_min/max` | a fingerprint condition, or a script converter that checks the firmware (`meta.device`); read the filter's source (`dump` gives its line) |
| `.friendly_name(model=, manufacturer=)`, the quirk's docstring | `model` (the product's model as sold; the model ID when nothing better is known), `vendor`, `description` |
| `.skip_configuration()` | no `configure` |
| `.device_automation_triggers(..)`, `SetDeviceAutomationTriggers` | `action` values (section 4) |

## 2. Clusters

| Quirk | Rhai |
|---|---|
| a custom cluster class (`CustomCluster`, `dump` lists its added attributes and commands) | `custom_cluster("<name>", <id>, #{ attr: #{ id, type, manufacturer_code } }, #{ manufacturer_code, commands, commands_response })`; a cluster with a standard ID that only adds attributes is named as herdsman's (`genOnOff`) and adds to it |
| `is_manufacturer_specific=True` | a `manufacturer_code`: the attribute's or the cluster's `manufacturer_id_override` (`dump` prints it), else the device's own (its node descriptor; zigbee2mqtt always names the code) |
| zigpy types (`t.uint16_t`, `t.enum8`, `t.Bool`, `t.CharacterString`, `t.LVBytes`) | `"uint16"`, `"enum8"`, `"boolean"`, `"char_str"`, `"octet_str"` |
| `_CONSTANT_ATTRIBUTES` | nothing to send: a value the quirk answers for the device. Leave it out, or a `default` of a custom `genBasic` attribute when a device reads it |
| `_update_attribute` / `handle_cluster_request` overrides | a script converter (`#{ cluster, types, convert }`) doing the same conversion; port the logic line by line |
| `.replaces(..)` / `.removes(..)` of a standard cluster the device has wrong | usually nothing: the script only reads what it needs. A cluster ZHA removes so no entity appears: no expose for it |
| `ReplaceEndpoint` / `AddEndpoint` (device types) | nothing, or `endpoint` names when the script must address the endpoint |

## 3. Entities → exposes

ZHA's scale: a sensor shows `raw * multiplier / divisor`, a number `raw * multiplier`. Our
`numeric` divides: `scale` = `divisor / multiplier` (multiplier 0.1 → `scale: 10`). `min`, `max`,
`step` are in shown units on both sides: `value_min`, `value_max`, `value_step`.

| Quirk (`dump` kind) | Rhai |
|---|---|
| `.sensor(attr, cluster, ..)` (`ZCLSensorMetadata`) | `numeric(#{ name, cluster, attribute, unit, scale, access: "STATE_GET" })`, or the preset / extend of its device class (below) |
| `.sensor(..)` of an enum attribute | `enum_lookup(#{ .., access: "STATE_GET" })` |
| `.number(..)` (`NumberMetadata`) | `numeric(#{ .., value_min, value_max, value_step, access: "ALL" })` |
| `.enum(..)` (`ZCLEnumMetadata`, select) | `enum_lookup(#{ name, cluster, attribute, lookup: [["name", value], ..] })`, names in snake case (`Auto_Detect` → `auto_detect`), in the enum's order |
| `.switch(..)` (`SwitchMetadata`) | `binary(#{ name, cluster, attribute, value_on: ["ON", on_value], value_off: ["OFF", off_value] })`; `force_inverted` swaps the two |
| `.binary_sensor(..)` (`BinarySensorMetadata`) | `binary(#{ .., access: "STATE_GET", value_on: [true, 1], value_off: [false, 0] })` or its preset |
| `.write_attr_button(attr, value)` | `enum_lookup(#{ name, cluster, attribute, lookup: [["RESET", value]], access: "SET", entity_category: "config" })` (herdsman's pattern, e.g. `reset_pairing`) |
| `.command_button(command, cluster, ..)` | a toZigbee script converter for the key sending the command, exposed as `e::enum_(name, access::SET, ["press"])` |
| `entity_type=EntityType.CONFIG` / `DIAGNOSTIC` | `entity_category: "config"` / `"diagnostic"` |
| `translation_key` / `fallback_name` | `name` in snake case (the zigbee2mqtt name of the same thing when there is one), `description` from the fallback name |
| `reporting_config=ReportingConfig(min_interval, max_interval, reportable_change)` | `reporting: #{ min, max, change }` |
| `endpoint_id=N` on several entities of one kind | `endpoint_names` (one expose per endpoint, `<name>_<endpoint>`) |

Device classes and units: use zigbee2mqtt's preset when there is one, so Home Assistant gets the
same entity as from zigbee2mqtt.

| ZHA device class | zigbee2mqtt |
|---|---|
| sensor `temperature`, `humidity`, `illuminance`, `pressure`, `co2`, `pm25`, `pm10`, `volatile_organic_compounds` | `temperature()`, `humidity()`, `illuminance()`, `pressure()`, `co2()`, `e::pm25()`, `e::pm10()`, `e::voc()` |
| sensor `power`, `energy`, `voltage`, `current` | `electricity_meter(..)` when they are the metering clusters, else `e::power()`, `e::energy()`, `e::voltage()`, `e::current()` |
| sensor `battery` | `battery(..)` |
| binary `moisture` | `e::water_leak()` |
| binary `motion`, `occupancy` | `occupancy` (`e::occupancy()`) |
| binary `door`, `window`, `opening` | `e::contact()`: **`contact: false` is open**, the inverse of ZHA's `on` |
| binary `smoke`, `gas`, `carbon_monoxide`, `tamper` | `e::smoke()`, `e::gas()`, `e::carbon_monoxide()`, `e::tamper()` |
| binary `battery` (low) | `e::battery_low()` |
| binary `problem` and others | `binary` with a descriptive name |

ZHA's units are Home Assistant's strings, which are zigbee2mqtt's too (`°C`, `%`, `lx`, `s`, `min`,
`h`, `W`, `kWh`, `V`, `mV`, `A`, `ppm`, `µg/m³`, `hPa`).

## 4. Remotes

`.button_event(..)` / `ButtonEventMetadata` and device automation triggers describe which command
(cluster, endpoint, command, args) is which press. zigbee2mqtt publishes them as `action`:

* Standard commands (on / off / toggle / level / move / stop / scenes): `commands_on_off`,
  `commands_level_ctrl`, `commands_scenes` with `endpoint_names` when the buttons are endpoints.
  zigbee2mqtt's action names (`on`, `brightness_move_up`, `brightness_stop`, `on_<endpoint>`), not
  ZHA's trigger names.
* Vendor commands or attribute reports: `action_enum_lookup(..)` or a script converter setting
  `action` to `<button>_<single|double|hold|release>`.

## 5. Tuya

`dump` prints each datapoint with the attribute it fills and the converter's source. ZHA's
attribute type tells the datapoint's type:

| Quirk | Rhai (`tuya::datapoints([[dp, "name", converter], ..])` with `tuya::base(#{ .. })`) |
|---|---|
| `.tuya_dp(dp_id, ep_attribute, attribute_name, converter=lambda x: x / 10)` | `[dp, "name", #{ divide_by: 10 }]`; `lambda x: x * 10` → `#{ multiply_by: 10 }`; none → `"raw"`; other lambdas → a `#{ from: |v, meta| .., to: |v, meta| .. }` closure with the same arithmetic |
| `.tuya_switch(..)`, a `t.Bool` attribute | `[dp, "name", "onOff"]` for `ON` / `OFF`, `"raw"` with a `binary` expose of `true` / `false` |
| `.tuya_enum(..)`, an enum attribute | `[dp, "name", #{ lookup: [["a", tuya::enum_(0)], ..] }]` in the enum's order |
| `.tuya_number(..)` with `multiplier` | `#{ divide_by: n }` where `n` = 1 / multiplier, and the range in shown units |
| `.tuya_battery(dp_id)` | `[dp, "battery", "raw"]` with `e::battery()` (ZHA maps it to the power configuration's percentage: check its `scale`) |
| `.tuya_temperature(dp_id, scale)`, `.tuya_humidity(..)`, `.tuya_illuminance(..)` | `[dp, "temperature", #{ divide_by: n }]` etc., with the preset exposes |
| `tuya_dp_multi` (one datapoint, several attributes) | one datapoint entry whose converter sets several keys (`tuya::with_state(value, #{ .. })`), or the main key plus a script converter |
| `TuyaMCUCluster` v1 with `dp_to_attribute` | the same, from the mapping |
| `tuya_dp(.., dp_converter=..)` (device value ← attribute) | the `to` side of the converter |

A datapoint ZHA maps to a standard cluster (`compare` shows `?`, `dump` shows
`power.battery_percentage_remaining`, `illuminance.measured_value`, `ias_zone.zone_status`) is what
zigbee2mqtt's preset exposes for it: `battery`, `illuminance`, the IAS zone's alarm (`water_leak`,
`contact`, ...). ZHA's converter tells the raw value's scale (`10000 * log10(x) + 1` is lux →
zigbee2mqtt's measured value, so the datapoint carries lux).
