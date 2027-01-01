# zigbee-herdsman-converters → Rhai mapping

The source of truth for what exists is `crates/devices/src/script/` (registrations: `modules/` for
`e::` / `fz::` / `tz::` / `zcl::` / vendor modules, `extend_fns/` for modern extends) and
`crates/devices/src/converters/`, `extends/`, `light/`, `vendors/`, `exposes.rs` (implementations). If
something below disagrees with the code, the code wins. Grep `crates/devices/definitions/` (`crates/devices/definitions/<brand>/<device>.rhai`) for real examples.

## Contents
1. Definition keys
2. Exposes (`e::`, `access::`)
3. Modern extends
4. Vendor modules (`tuya::`, `sonoff::`, `lumi::`)
5. Legacy converters (`fz::`, `tz::`) and script converters
6. ZCL actions (`zcl::`) for configure / toZigbee / poll
7. Not supported from scripts (needs Rust)
8. Rhai pitfalls

## 1. Definition keys

```rhai
device(#{
    zigbee_model: ["lumi.plug.maeu01"],                 // zigbeeModel
    fingerprint: [#{ model_id: "TS0601", manufacturer_name: "_TZE200_x", type: "EndDevice",
                     endpoints: [#{ id: 1, profile_id: 260, device_id: 81, input_clusters: [0, 6], output_clusters: [25] }],
                     priority: 0 }],                    // fingerprint (modelID → model_id, ...)
    // Green Power: #{ model_id: "GreenPower_2", ieee_addr: "^0x00000000017.....$" } (ieeeAddr:
    // only an anchored address with `.` wildcards)
    white_label: [#{ vendor: "SONOFF", model: "MINI-ZBD", description: "...", fingerprint: [...] }],
    model: "SP-EUC01", vendor: "Aqara", description: "Smart plug EU",
    version: "0.0.1",                                   // herdsman `version` (default "0.0.0"): a new one configures the devices again
    device_type: "Router",                              // m.forceDeviceType({type})
    ota: true,                                          // ota: true, or #{ manufacturer_name, model_id, ota_header_string, hardware_version_min, hardware_version_max }
    exposes: [ ... ],                                   // exposes (static list)
    exposes: |device, options| [ ... ],                 // exposes: (device, options) => [...] (see 2.)
    device_exposes: [ ... ],                            // the same from per-entry conditions (see 2.)
    options: [ ... ],                                   // options (Expose list)
    extend: [ ... ],                                    // modern extends (native, see 3.)
    from_zigbee: [ ... ],                               // fromZigbee
    to_zigbee: [ ... ],                                 // toZigbee
    configure: [ ... ],                                 // configure: a list of zcl:: actions, run in order
    poll: #{ interval: 1800, option: "x_poll_interval", actions: [ ... ] },   // m.poll / onEvent polling (also in extend(#{..}))
    on_event: [#{ events: ["deviceAnnounce"], actions: [ ... ] }],  // onEvent: fixed steps, or a closure |event, meta| (see 6.)
    override_ha_discovery_payload: |payload, options| { ..; payload },  // meta.overrideHaDiscoveryPayload (see 6.)
    endpoints: [["l1", 1], ["l2", 2]],                  // endpoint: (device) => ({l1: 1, l2: 2})
    endpoints: |device| #{ "default": 11 },             // endpoint: (device) => {..} reading the device (see below)
    multi_endpoint: true, multi_endpoint_skip: ["power"], // meta.multiEndpoint / multiEndpointSkip
});
```

**Index fields are literals.** `model`, `zigbee_model`, `fingerprint` and each white label's
`fingerprint` are read from the script's text without running it (the build indexes the bundled
scripts, `crates/devices/src/registry/literal.rs`), so they must be literal strings, numbers,
lists and maps: no constants, function calls or `.map(..)`. Write `tuya.fingerprint(..)` /
`tuya.whitelabel(..)` out as one map per manufacturer name. A computed one fails the build with
the file and line. The other keys are evaluated as usual. One `device(#{..})` per script, at the
top level (not inside a function, `if` or loop).

**Multi-endpoint devices.** `m.deviceEndpoints({endpoints: {l1: 1, l2: 2}, multiEndpointSkip})` →
`device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]], multi_endpoint_skip: [...] })` in `extend`
(or the `endpoints` / `multi_endpoint` keys above for a definition-level `endpoint` + `meta`). Use
the array form: a map is sorted by name. Shelly's `shellyDeviceEndpoints` (only the endpoints the
device has) is `shelly::device_endpoints(...)`. An `endpoint` function that reads the device's
endpoints is a closure `endpoints: |device| ..` returning the map (or the `[[name, id]]` array):
`device.getEndpoint(12)` → `device.get_endpoint(12)` (`()` when missing, so test `!= ()`),
`device.endpoints.find((e) => e.inputClusters.includes(6))?.ID ?? 1` →
`let on = device.endpoints.filter(|e| 6 in e.input_clusters); if on.is_empty() { 1 } else { on[0].id }`
(`crates/devices/definitions/gledopto/gl_c_007_2id.rhai`). Quote `"default"`: it is a reserved word in Rhai. It is
called whenever a name is resolved, like herdsman's; a failing one is logged and names nothing.
With endpoint names:

* fromZigbee: native converters postfix like herdsman (`state_l1`, `power_l2`, `action: "on_3"`);
  script converters call `postfix_with_endpoint_name("state", msg, meta)` (`msg.endpoint_name` is
  herdsman's `getEndpointName`).
* toZigbee: zigbee2mqtt's routing is native. `state_l1` / `<device>/l1/set` reach the converter
  as key `state` with `meta.endpoint_name == "l1"`, actions without an explicit endpoint go to
  endpoint 1, and the optimistic state gets `_l1` back. A converter limited to some endpoints
  (herdsman `{...tz.x, endpoints: [...]}`) has `endpoints: ["l1", "l2"]` in its map; a native one is
  `tz::x().with_endpoints(["l1", "l2"])`.
* Extends with `endpointNames`: `on_off`, `electricity_meter`, `commands_on_off`,
  `commands_level_ctrl`, `commands_window_covering` take `endpoint_names: [...]`.

* `tuya.fingerprint("TS0601", ["_TZE200_a", "_TZE200_b"])` → one fingerprint map per manufacturer name.
  `applicationVersion` → `app_version`. Herdsman matches only a definition's own fingerprints (not its
  white labels'), so a white label ported alone whose base matches on `applicationVersion` needs
  those fingerprints with a higher `priority` than the competing definition (`crates/devices/definitions/nous/a6z_polling.rhai`);
  `rhaiport compare --app-version N` compares such a device.
* `tuya.whitelabel("Lidl", "HG08007", "desc", ["_TZ3210_x"])` / a `whiteLabel` entry with a fingerprint:
  either a `white_label` entry in the base definition's script, or (when only the white label is
  wanted) its own script whose `fingerprint` combines the base modelID with the white label's
  manufacturer names, and model / vendor / description of the white label (see
  `crates/devices/definitions/lidl/hg08007.rhai`, `crates/devices/definitions/nous/dz.rhai`).
* A `whiteLabel` entry without fingerprint only matters for documentation; it can be listed in
  `white_label` with the base fingerprint, or left out.
* Unknown keys are ignored silently. Check spelling against this list.

## 2. Exposes

| herdsman | Rhai |
|---|---|
| `e.switch()` | `e::switch_()` |
| `exposes.switch().withState("state", false, description)` | `e::bare_switch().with_state("state", false, description)` |
| `e.battery()`, `e.battery_low()`, `e.battery_voltage()`, `e.contact()`, `e.tamper()`, `e.temperature()`, `e.humidity()`, `e.power()`, `e.energy()`, `e.voltage()`, `e.current()`, `e.device_temperature()`, `e.power_outage_memory()`, `e.consumer_connected()`, `e.led_disabled_night()`, `e.button_lock()`, `e.effect()`, `e.ac_frequency()`, `e.produced_energy()`, `e.energy_produced()`, `e.carbon_monoxide()`, `e.water()`, `e.water_leak()`, `e.gas()`, `e.smoke()`, `e.child_lock()`, `e.co2()`, `e.power_factor()`, `e.power_apparent()`, `e.power_reactive()`, `e.aqi()`, `e.hcho()`, `e.pm10()`, `e.pm25()`, `e.voc()` | same name under `e::` |
| `e.power_outage_count(resetsWhenPairing)`, `e.trigger_count(sinceScheduledReport)` | `e::power_outage_count(bool)`, `e::trigger_count(bool)` (no argument = `true`) |
| `e.overload_protection(min, max)`, `e.auto_off(offTime)` | `e::overload_protection(min, max)`, `e::auto_off(t)` |
| `e.numeric(name, ea.STATE)` | `e::numeric(name, access::STATE)` |
| `e.binary(name, ea.ALL, "ON", "OFF")` | `e::binary(name, access::ALL, "ON", "OFF")` |
| `e.enum(name, ea.STATE_SET, ["a", "b"])` | `e::enum_(name, access::STATE_SET, ["a", "b"])` |
| `e.text(name, ea.STATE)` | `e::text(name, access::STATE)` |
| `e.composite(name, property, ea.ALL).withFeature(f)` | `e::composite(name, property, access::ALL).with_feature(f)` |
| `e.list(name, ea.STATE, itemExpose).withLengthMin(a).withLengthMax(b)` | `e::list(name, access::STATE, item).with_length_min(a).with_length_max(b)` (`.with_length(a, b)` sets both) |
| `.setAccess("state", ea.STATE_SET)` (e.g. Tuya's `te.switch()`) | `.set_access("state", access::STATE_SET)` |
| `.withPreset(name, value, description)` | `.with_preset(name, value, description)` |
| `e.power_on_behavior(["off", "on", "toggle", "previous"])` | `e::power_on_behavior([..])` (`e::power_on_behavior()` has all four) |
| `utils.exposeEndpoints(expose, endpointNames)` | `e::expose_endpoints(expose, names)`: a copy per endpoint (`names` `()` → the expose alone); like herdsman's `clone()`, a copy's presets become an object (`{"0": ..}`), so compare it (`crates/devices/definitions/ubisys/ld6.rhai`) |
| `e.light().withBrightness().withMinBrightness().withMaxBrightness().withColorTemp([150, 500]).withColorTempStartup([150, 500]).withColor(["xy"])` | `e::light().with_brightness().with_min_brightness().with_max_brightness().with_color_temp([150, 500]).with_color_temp_startup([150, 500]).with_color(["xy"])` (feature access: `.set_access("state", access::STATE_SET)`) |
| `e.cover_position()`, `e.cover_position_tilt()`, `e.cover_tilt()`, `e.cover().withPosition().withTilt()`, `e.cover_mode()` | same names under `e::` (`e::cover().with_position().with_tilt()`) |
| `e.climate().withSetpoint(p, min, max, step, access).withLocalTemperature(access, description).withLocalTemperatureCalibration(min, max, step, access).withSystemMode(modes, access, description).withRunningState(modes, access).withRunningMode(..).withFanMode(..).withSwingMode(..).withPreset(modes, description).withPiHeatingDemand(access).withPiCoolingDemand(access).withControlSequenceOfOperation(modes, access).withSetpointChangeSource().withAcLouverPosition(..)` | `e::climate()` with the same builders in snake case (`with_setpoint`, `with_local_temperature`, ...; trailing arguments optional as in herdsman). The deprecated `withWeeklySchedule(modes, access)` is `with_weekly_schedule(["heat"])` (access ALL) |
| `e.away_mode()`, `e.window_detection()` | `e::away_mode()`, `e::window_detection()` |
| `e.valve_detection()`, `e.auto_lock()` (switches; `auto_lock` is `AUTO` / `MANUAL`) | `e::valve_detection()`, `e::auto_lock()` |
| `e.fan().withState(property, access).withModes(modes, access).withSpeed(min, max, access)` | `e::fan().with_state().with_modes([..]).with_speed(1, 5)` (trailing arguments optional; `withModes` and `withSpeed` exclude each other with herdsman's error) |
| `e.action(["single", ...])` | `e::action(["single", ...])` (the static `action` exposes are merged into one, appended last, like herdsman; one in `device_exposes` stays in place) |
| `.withUnit/.withDescription/.withLabel/.withCategory/.withAccess/.withProperty/.withEndpoint/.withValueMin/.withValueMax/.withValueStep` | `.with_unit(...)` etc. (snake_case) |
| `.withHomeAssistant({icon: "mdi:target", deviceClass: "duration"})` | `.with_homeassistant(#{ icon: "mdi:target", deviceClass: "duration" })` (herdsman's keys as they are) |
| `ea.STATE, SET, GET, STATE_SET, STATE_GET, ALL` | `access::STATE` ... |

Presets missing from `e::` (check `expose_module()` in `crates/devices/src/script/modules/expose.rs`) can be built with
`e::numeric/binary/enum_/text` + `with_*` so the JSON matches. Add a Rust preset only if it is
needed often. Composite exposes can be built with `e::composite(...)`. Light / climate / cover exposes come from
native extends only (e.g. `light(...)`).

**Firmware gated exposes** (`result.exposes = [(device) => !isDummyDevice(device) &&
device.softwareBuildID && semver.valid(sw) && semver.gt(sw, "3.4.0") ? [...] : []]`):
`when_sw_build(extend, "gt" | "gte" | "lt" | "lte", "3.4.0", #{ loose: false, expose_on_dummy: false })`
keeps the extend's converters and shows its exposes only when the device's softwareBuildID
compares so (strict node-semver; `loose: true` for `semver.*(.., true)`). Check both sides with
`rhaiport compare MODEL --sw-build-id 3.5.0`. Elsewhere (a configure, a converter)
`semver.valid(v, loose)` → `semver_valid(v, loose)` (a bool) and `semver.gte(a, b, loose)` →
`semver_compare(a, b, loose) >= 0` (-1, 0 or 1; an invalid version throws node-semver's
`TypeError: Invalid Version: <v>`), see `crates/devices/definitions/ubisys/base/local.rhai`.

**Exposes functions** (`exposes: (device, options) => [...]`): `exposes: |device, options| [...]`,
called for each device (and for herdsman's dummy device, which `bridge/definitions` and the
options use) and placed where herdsman puts the function (before the extends' exposes). `device`
has herdsman's fields in snake case: `ieee_address`, `network_address`, `type`, `model_id`, `manufacturer_name`,
`manufacturer_id`, `power_source`, `app_version`, `stack_version`, `hw_version`, `zcl_version`,
`date_code`, `sw_build_id`, and `endpoints` (`[#{ id, profile_id, device_id, input_clusters,
output_clusters }]`, read with `device.get_endpoint(id)`); a missing field is `()`. The dummy
device has only `is_dummy_device` (`utils.isDummyDevice(device)` → `is_dummy_device(device)`), so
`device?.manufacturerName === ".."` is false for it, as in herdsman (`!device` is always false:
herdsman always passes a device). `device.manufacturerName === ".."` →
`device.manufacturer_name == ".."`, `[..].includes(device.manufacturerName)` →
`device.manufacturer_name in [..]`; build the list with `let exposes = [..]; exposes += [..];
exposes`. `options` is the device's options. A failing function is logged (`Failed to process
exposes for '<ieee>'`) and exposes nothing, like herdsman. The tuya batch scripts generate these
closures from herdsman's results for every device of the definition (`scripts/rhaiport/translate/exposes_fn.py`),
see `crates/devices/definitions/neo/nas_wv03b.rhai`; `rhaiport compare --dummy` compares the dummy device.

**Per-entry conditions** (an older form of the same): `device_exposes: [...]`,
evaluated per device and placed where herdsman puts the function (before the extends' exposes).
Entries are exposes or `e::if_endpoints(expose_or_array, [ids])`: included when the device has all
these endpoints (`device.getEndpoint(id) !== undefined`). `#{ dummy: false }` as third argument
leaves them out for herdsman's dummy device (`if (utils.isDummyDevice(device)) return []`).
Manufacturer conditions (`[...].includes(device.manufacturerName)`) are
`e::if_manufacturer(expose_or_array, [names])` / `e::unless_manufacturer(expose_or_array, [names])`,
with the same `#{ dummy }` option for herdsman's dummy device (it is `{isDummyDevice: true}`, so
`!device || ..` never holds for it: `[..].includes(device.manufacturerName)` is `dummy: false`, its
negation the default `dummy: true`); `crates/devices/definitions/nous/l14.rhai` is an example. Exact firmware conditions
(`device.softwareBuildID === ".."`) are `e::if_sw_build(expose_or_array, [ids])` /
`e::unless_sw_build(expose_or_array, [ids])`, with the same `#{ dummy }` option; for semver
comparisons of an extend use `when_sw_build`.
`shelly::switch_input_exposes(#{ sw1: 2 })` is `shellySwitchInputExposes`. A local modern extend
with its own exposes / device exposes / converters / configure is `extend(#{ ... })` (same keys
as a definition) in the `extend` list. An entry may also be a list of extends, so a base-module
function can return several (`{...m.enumLookup(args), toZigbee}` →
`[without_to_zigbee(enum_lookup(args)), extend(#{ to_zigbee: [..] })]`; `without_configure(ext)`
drops the configure steps when the spread replaces them). `e::light_color_options()` is
`e.light_color_options()`, `e::warning().remove_feature("level")` is
`e.warning().removeFeature("level")`, and `e.light().features.find((f) => f.name ===
"x").withDescription("..")` is `.set_description("x", "..")`.

`prepareDefinition` behaviour is reproduced natively: calibration / precision options for
numeric exposes are added automatically, and `linkquality` is appended. Don't add them by hand.

## 3. Modern extends (`extend: [...]`)

| herdsman (`m.` = modernExtend) | Rhai |
|---|---|
| `m.onOff({powerOnBehavior: false, configureReporting, description, skipDuplicateTransaction})` | `on_off(#{ power_on_behavior: false, configure_reporting: true, description: "...", skip_duplicate_transaction: false })` / `on_off()` |
| `m.occupancy({reporting, reportingConfig, pirConfig, endpointNames})` | `occupancy(#{ reporting: false, reporting_config: #{min, max, change} or false, pir_config: ["otu_delay", ..], endpoint_names })` / `occupancy()` (incl. the `no_occupancy_since` option and its timers; `reporting: false` configures nothing, `reporting_config: false` only reads; `ultrasonicConfig` / `contactConfig` are not ported) |
| `m.illuminance({reporting, access, endpointNames, scale})` | `illuminance(#{ reporting: false, access: "STATE", endpoint_names: [..], scale: "raw" })` / `illuminance()` (lux from the logarithmic value; `scale: "raw"` is herdsman's `scale: (v) => v`, another scale function a closure `scale: |v, meta| ..` returning the lux (herdsman's `scale(value, "from")`; the published value still gets herdsman's `illuminance` precision); `illuminance_raw` with the device option) |
| `m.co2()`, `m.pm25()`, `m.soilMoisture()`, `m.deviceTemperature()` (and `m.temperature` / `m.humidity` / `m.pressure` with other arguments) | `numeric(#{..})` with herdsman's defaults merged in (rhaiport `NUMERIC_PRESETS`); `reporting.change` may be fractional (CO2: `5e-05`) |
| `m.light({colorTemp: {range: [153, 500], startup}, color: {modes: ["xy", "hs"], applyRedFix, enhancedHue}, effect, powerOnBehavior, configureReporting, turnsOffAtBrightness1})` | `light(#{ color_temp: #{ range: [153, 500], startup: true }, color: #{ modes: ["xy"], apply_red_fix: false, enhanced_hue: false }, effect: true, power_on_behavior: true, configure_reporting: false, turns_off_at_brightness1: false, endpoint_names: ["l1", "l2"], homeassistant: #{ "name": "..." }, level_config: #{ features: ["on_level", "current_level_startup"] }, level_reporting_config: #{ min: 1, max: 3600, change: 1 } })` (`endpointNames`: a light, effect and power on behavior per endpoint, `/set` of the light restricted to them; `configureReporting` binds / reports / reads every endpoint with the cluster); every light has `fz.level_config` / `tz.level_config`, `level_config: #{ features: [...] }` adds the expose (all features without a list), `level_reporting_config: #{ min, max, change }` the currentLevel reporting of `configure_reporting` |
| `philips.m.light(args)` | `philips_light(#{ ..m.light args.., hue_effect: true, gradient: false })`: the args as `m.light` gets them (Philips defaults applied: `turns_off_at_brightness1`, `effect: false` with Hue effects, colors xy + hs, enhanced hue). The core light keys go through the standard converters, or with the `hue_native_control` option one `manuSpecificPhilips2` `multiColor` command; Hue power on behavior, Hue effects (`effect`, `effect_speed`, `effect_color`), gradients (`gradient_scene`, `gradient`, `gradient_style` / `_scale` / `_offset`), state reports of `manuSpecificPhilips2`. `hue_power_on_behavior` uses the cached `colorCapabilities` (herdsman reads it). rhaiport maps the dumped `MUTATED m.light` with `philips.tz.hue_power_on_behavior` |
| `gledoptoLight(args)` / `ledvanceLight(args)` (also OSRAM, Sylvania) / `mullerLichtLight(args)` | `gledopto_light(#{..})` / `ledvance_light(#{..})` / `muller_licht_light(#{..})`: same map as `light`, pass the vendor defaults explicitly (Gledopto: `power_on_behavior: false`, color modes xy+hs; LEDVANCE: `power_on_behavior: false`). Gledopto: transitions ×3.3, 0.4 s default for color, ON + derived color / color_temp after color changes, On, a 1 s wait, then the level for GL-S-007ZS / GL-C-009. LEDVANCE: manuSpecificOsram cluster + `set_transition` / `remember_state`. Müller Licht: `tint_scene`. In the dump these show as `MUTATED m.light`; rhaiport maps the known diffs. |
| `ikea.ikeaLight(args)` | `ikea_light(#{..})`: same map as `light`, plus `color_temp: #{via_color: true}`. IKEA defaults applied natively (`color_temp: true` = 250..454, no `level_config` = `execute_if_off` + `current_level_startup`); add `ota: true` to the definition. Natively: `light_color_options` expose and `unfreeze_support` option + trackFreezing on color lights, the `deviceAnnounce` restore of reporting / `execute_if_off` / `on_level` (`Action::Restore(Restore::Reporting)`), no OFF transition on firmware > 1.0.012 (loose semver). herdsman's IKEA brightness transition rule (manufacturer 4476) lives in the light converters for every device |
| `m.windowCovering({controls: ["lift", "tilt"], stateSource, configureReporting, coverInverted, coverMode, endpointNames})` | `window_covering(#{ controls: ["lift"], state_source: "tilt", configure_reporting: true, cover_inverted: false, cover_mode: false, endpoint_names: [...] })`; the definition's `meta.coverPositionTiltDisableReport` (read by its `tz.cover_position_tilt`) is `disable_report: true` |
| `m.customTimeResponse("1970_UTC" \| "2000_LOCAL")` | `custom_time_response("1970_UTC")` (genTime read requests of the device; without it they get zigbee-herdsman's answer, genBasic its defaults, other clusters UNSUPPORTED_ATTRIBUTE) |
| `m.customLocalTemperatureCalibrationRange({min, max})` | `custom_local_temperature_calibration_range(#{ min, max })` (only redefines the attribute; writes aren't range checked) |
| `fz.brightness`, `tz.ignore_transition` / `tz.ignore_rate`, `tz.light_brightness_move` | `fz::brightness()`, `tz::ignore("transition")` / `tz::ignore("rate")`, `tz::light_brightness_move()` |
| `m.battery({voltage, percentage, lowStatus, voltageReporting, percentageReporting, ...})` | `battery(#{ voltage: true, percentage: true, low_status: false, voltage_reporting: false, percentage_reporting: true, percentage_reporting_config: #{min, max, change} or false, voltage_reporting_config: #{...} or false, low_status_reporting_config: #{...}, dont_divide_percentage: false, voltage_to_percentage: #{ min, max } })` |
| `meta: {battery: {voltageToPercentage: {min, max}}}` | `fz::battery(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } })` in `from_zigbee` (`vOffset` → `v_offset: 1000`, added to the voltage first), or `battery_voltage_to_percentage(v, min, max)` inside a script converter (`utils.batteryVoltageToPercentage(v, "3V_2100")` → `battery_voltage_to_percentage(v, "3V_2100")`, also `"3V_1500_2800"`; the voltage in mV is an integer or a float) |
| `m.iasZoneAlarm({zoneType: "contact", zoneAttributes: ["alarm_1", "tamper", "battery_low"], zoneStatusReporting})` | `ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "tamper", "battery_low"], zone_status_reporting: true })` (`zone_status_reporting`: `true` or `#{ min, max, change }` over MIN / MAX / 0; `description`, `invert_alarm: true`, `endpoint_id: 2`, `alarm_timeout: true` (the `<zone>_timeout` option and its timer), `manufacturer_zone_attributes: [#{ name, bit, value_on, value_off, description, entity_category }]`; `keepAliveTimeout` is not ported) |
| `m.skipDefaultResponse()` | `skip_default_response()` (the controller sends the device's frames no default response) |
| `m.temperature({reporting: {min, max, change}, valueMin, valueMax})`, `m.humidity(...)` | `temperature(#{ reporting: #{ min: 5, max: 3600, change: 20 }, value_min, value_max })` (`reporting: false` disables), `humidity(...)` |
| `m.actionEnumLookup({actionLookup, cluster, attribute, endpointNames, buttonLookup, extraActions})` | `action_enum_lookup(#{ action_lookup: [["single", 1], ...], cluster, attribute, endpoint_names, button_lookup: [[name, ep], ...], extra_actions })` (`commands: ["commandTuyaAction"]` replaces the attribute report types; `parse: (msg, attr) => ..` is a closure `parse: |msg, attr| ..` returning the value to look up) |
| `m.bindCluster({cluster, clusterType, endpointNames})` | `bind_cluster(#{ cluster, cluster_type: "input" / "output", endpoint_names })` (`bind_cluster("name")`: input side, every endpoint with the cluster) |
| `m.electricityMeter({cluster: "electrical", voltage: false, ...})` | `electricity_meter(#{ cluster: "electrical", power: false, voltage: false, current: false, energy: false, ... })` (`cluster: "metering"`: seMetering only, power from `instantaneousDemand`; `power: #{ cluster: "metering" }` with cluster `both`; per property `#{ min, max, change, divisor, multiplier }`, `min` / `max` in seconds or `"1_HOUR"`-style names; `three_phase: true`, `power_factor`, `apparent_power`, `electrical_measurement_type: "dc" / "both"`, `fz_metering: <extend>`, `tariffs: true` (the tier summations `energy_tier_1/2`, `produced_energy_tier_1/2`), `status` / `extended_status`; `fz_metering: false` / `fz_electrical_measurement: false` leave the extend's converter out, for a local converter in `from_zigbee` (herdsman's `fzMetering: fzLocal.x`)) |
| `m.gasMeter({cluster: "metering", power: false, ...})` | `gas_meter(#{ cluster: "metering", power: false, ... })`: the `electricity_meter` arguments; `fz.gas_metering` (`volume_flow_rate`, `gas`, `status`, `extended_status`), status and extendedStatus reported |
| `m.linkQuality({reporting, attribute, reportingConfig})` | `link_quality(#{ reporting: true, attribute: "zclVersion", reporting_config: #{ min, max, change } })` / `link_quality()`: genBasic reports publish `linkquality`; `reporting` binds genBasic and reports the attribute (1 to 4 hours) |
| `m.thermostatUi({endpointNames})` | `thermostat_ui(#{ endpoint_names: [..] })` / `thermostat_ui()`: `temperature_display_mode` / `keypad_lockout`, keypadLockout reporting; its other arguments keep their defaults |
| `m.fanControl({endpointNames})` | `fan_control(#{ endpoint_names: [..] })` / `fan_control()`: a fan (`state`, `fan_mode`) of `hvacFanCtrl`, fanMode reporting (`reporting: false` leaves it out); its other arguments keep their defaults |
| `m.writeTimeDaily({endpointId})` | `poll: [#{ interval: 86400, actions: [zcl::write_local_time(1)] }]` (genTime `time`: local seconds since 2000, sent when the device is awake) |
| `tz.electrical_measurement_power` | `tz::electrical_measurement_power()` |
| `tz.metering_power` / `tz.currentsummdelivered` | `tz::metering_power()` / `tz::currentsummdelivered()` |
| `m.iasWarning({reversePayload, maxDuration})` | `ias_warning()` / `ias_warning(#{ reverse_payload: true, max_duration: true or #{ min, max } })` (the `warning` composite, ssIasWd `startWarning`) |
| `tz.warning` | `tz::warning()` (legacy defaults; SIRZB-110/111, SRAC-23B-ZBSR, AV2010/29A, AV2010/24A quirks by model) |
| `fz.level_config` / `tz.level_config` | `fz::level_config()` / `tz::level_config()` |
| `fz.lighting_ballast_configuration` / `tz.ballast_config` | `fz::lighting_ballast_configuration()` / `tz::ballast_config()` |
| `tz.battery_percentage_remaining` | `tz::battery_percentage_remaining()` |
| `tz.power_source` | `tz::power_source()` (`power_source` and `charging`) |
| `m.pressure({reporting, fzConvert})` | `pressure(#{ reporting: #{..} or false, from_zigbee: lumi::fz_pressure() })` (`from_zigbee` replaces the numeric's converter) |
| `m.identify({isSleepy: true, endpointNames: ["l1"]})` | `identify(#{ is_sleepy: true, endpoint_names: ["l1"] })` |
| `m.genericGreenPower()` | `generic_green_power()` (the commands of a Green Power device as `action` / `payload`) |
| `m.binary({name, cluster, attribute, valueOn: ["ON", 1], valueOff: ["OFF", 0], description, access, entityCategory, label, reporting, zigbeeCommandOptions: {manufacturerCode}})` | `binary(#{ name, cluster, attribute, value_on: ["ON", 1], value_off: ["OFF", 0], description, access: "ALL", entity_category: "config", label, reporting: #{min, max, change}, manufacturer_code: 0x1286 })`. `endpointName(s)` → `endpoint_name` (one or an array): an expose per endpoint (`<name>_<endpoint>`), reports only from those endpoints. The same `endpoint_names` exists for `numeric` / `enum_lookup` |
| `cluster: 0xfc11, attribute: {ID: 0x2000, type: 0x20}` (an attribute by ID) | `cluster: 0xfc11, attribute: #{ id: 0x2000, type: 0x20 }` (`type` as number or name, used for writes); reports carry the ID as key (`"8192"`) |
| `fzConvert: (model, msg, ...) => {...}` of `m.numeric` & co | herdsman's `fzConvert` replaces the extend's converter: `without_from_zigbee(numeric(...))` keeps exposes / toZigbee / configure, then a local `extend(#{ from_zigbee: [#{ cluster, types: ["attributeReport", "readResponse"], convert: |msg, meta| .. }] })` after it (rhaiport writes this from the hand translations in `scripts/rhaiport/translations/`); `fzConvert: () => {}` → `without_from_zigbee(numeric(...))`; `without_to_zigbee(ext)` drops an extend's toZigbee (`fromZigbee: [tuya.fz.datapoints]` without `tuya.tz.datapoints`) |
| `m.numeric({name, cluster, attribute, unit, valueMin, valueMax, valueStep, scale, precision, ...})` | `numeric(#{ name, cluster, attribute, description, unit, value_min, value_max, value_step, scale, precision, access, entity_category, reporting, manufacturer_code })` (a `scale` function of a read-only numeric is a closure `scale: |v, meta| ..`, herdsman's `scale(value, "from")`; of a writable one a map of two closures, `scale: #{ from: |v, meta| .., to: |v, meta| .. }`, herdsman's `"from"` and `"to"` directions, `to` returning a number). `tzConvertSet: (entity, key, value, meta) => ..` → `tz_convert_set: |key, value, meta| ..` returning `#{ actions, state }` (actions or `()`), `tzConvertGet` → `tz_convert_get: |key, meta| [actions]`; they replace the extend's own (also on `binary` / `enum_lookup`). A list of `name`, `description`, `label`, `homeassistant`, `unit`, `value_min`, `value_max`, `value_step` or `precision` with `endpoint_names` has one entry per endpoint (`()`: none), as herdsman's arrays; a list of one applies to every endpoint. The endpoints of one `name` share a converter (herdsman's `uniqueNames`); `binary` takes the lists of `description`, `label` and `homeassistant` |
| `whenClusterPresent(cluster, extend)` (stuckatprototype.ts; `third_reality.ts` `conditionalPressure()` likewise) | `when_cluster_present(extend, "msCO2")`: the extend's exposes only for a device with the input cluster on an endpoint (and for the dummy device), its configure steps only for such a device (each step keeps its own endpoints; one without runs on the first endpoint with the cluster) |
| `m.enumLookup({name, cluster, attribute, lookup: {celsius: 0, fahrenheit: 1}, ...})` | `enum_lookup(#{ name, cluster, attribute, description, lookup: [["celsius", 0], ["fahrenheit", 1]], ... })`. Use the array form to keep herdsman's order (a map is sorted by name) |
| `m.deviceAddCustomCluster("name", {ID: 0xfc11, attributes: {x: {ID: 0x0007, type: Zcl.DataType.UINT16, manufacturerCode}}})` | `custom_cluster("name", 0xfc11, #{ x: #{ id: 0x0007, type: "uint16", manufacturer_code: 0x1286 } })`; the cluster's own `manufacturerCode` goes in a 4th argument, `#{ manufacturer_code: 0x115f }`: reads, writes, reportings and commands to the cluster without a code of their own get it (also attribute IDs the cluster doesn't name). Commands go in the same options: `commands: #{ press: #{ id: 0x01, parameters: [#{ name: "button", type: "uint8" }], response: 0x02 } }`, `commands_response: #{ ack: #{ id: 0x02, parameters: [..] } }` (herdsman's shape, `ID` written `id`, type names or numbers; `buffer`, `list_uint8` and `list_miboxer_zones` too). A cluster named like one of herdsman's (`genOnOff`) adds to it, as in herdsman. An attribute keeps herdsman's `write`, `report`, `scene`, `required`, `min` and `max` (`bridge/definitions` publishes them); its `maxLen` / `default` are `max_len` / `default` (`manufacturerName: #{ id: 0x0004, type: "char_str", "default": "Computime", max_len: 32 }`, the key quoted: `default` is a Rhai keyword); the `default`s of a custom `genBasic` answer the device's genBasic reads, as zigbee-herdsman does |
| `m.onOff({endpointNames: ["l1", "l2"]})` | `on_off(#{ endpoint_names: ["l1", "l2"] })` (switch per endpoint, `tz.on_off` limited to them; configure covers every endpoint with genOnOff) |
| `m.commandsOnOff({commands: ["on", "off"], bind, endpointNames})` | `commands_on_off(#{ commands: ["on", "off"], bind: true, endpoint_names: [...] })` (commands sent to a group set `action_group`, unless the definition has `disable_action_group: true`, herdsman's meta `disableActionGroup`) |
| `m.commandsScenes({commands, bind, endpointNames})` | `commands_scenes(#{ commands: [...], bind: true, endpoint_names: [...] })` (`recall_<scene>`, `store_<scene>`, `add`, `remove`, `remove_all`) |
| `m.commandsColorCtrl({commands, bind, endpointNames})` | `commands_color_ctrl(#{ commands: [...], bind: true, endpoint_names: [...] })` (the 13 color command converters below) |
| `m.commandsLevelCtrl({commands, bind, endpointNames})` | `commands_level_ctrl(#{ commands: ["brightness_step_up", ...], bind: true, endpoint_names: [...] })` (adds the `simulated_brightness` option, simulated for move to level, step and move; commands sent to a group set `action_group`) |
| `m.commandsWindowCovering({commands, bind, endpointNames})` | `commands_window_covering(#{ commands: ["open", "close", "stop"], bind: true, endpoint_names: [...] })` |
| `m.electricityMeter({producedEnergy, acFrequency, configureReporting, endpointNames, power: {change}})` | `electricity_meter(#{ produced_energy: false, ac_frequency: false, configure_reporting: true, endpoint_names: [...], power: #{ change: 6 } })` (cluster `both`, AC, single phase; reporting change scaled by the device's divisor / multiplier unless forced with `#{ change }` for `power`, `voltage`, `current`, `energy`, `ac_frequency`, `produced_energy`; an object for `ac_frequency` / `produced_energy` enables it; configure covers every endpoint with the cluster). A fixed scale `current: #{ divisor: 1000, multiplier: 1 }` is saved instead of read; `fzElectricalMeasurement` → `fz_electrical_measurement: <extend>` |
| `m.deviceEndpoints({endpoints, multiEndpointSkip})` | `device_endpoints(#{ endpoints: [["l1", 1]], multi_endpoint_skip: [...] })` (see 1.) |
| `m.bindCluster({cluster: "genPollCtrl"})` | `bind_cluster("genPollCtrl")` |
| `m.thermostat({localTemperature, localTemperatureCalibration, setpoints, systemMode, runningState, runningMode, piHeatingDemand, ctrlSeqeOfOper})` | `thermostat(#{ local_temperature: #{ configure: #{ reporting: #{ min, max, change } } }, local_temperature_calibration: #{ values: #{ min, max, step } }, setpoints: #{ values: #{ occupiedHeatingSetpoint: #{ min, max, step } } }, system_mode: #{ values: [..] }, running_state: #{ values: [..] }, running_mode: #{ values: [..] }, pi_heating_demand: #{ .. }, ctrl_seqe_of_oper: #{ values: [..] } })`; each part also takes `to_zigbee` / `from_zigbee` / `configure: #{ skip: true }` and `configure.access`; `endpoint: "3"` puts the climate expose and configure on that endpoint. `setpoints.values` is also a list `[["occupiedHeatingSetpoint", #{..}], ["occupiedCoolingSetpoint", #{..}]]` when herdsman's order isn't the alphabetical one. `setpointsLimit: {minHeatSetpointLimit: {min, max, step}, ..}` → `setpoints_limit: [["minHeatSetpointLimit", #{ min, max, step }], ..]` (a list: herdsman's key order is the exposes' order), `programming_operation_mode: #{ values: [..] }`, `weekly_schedule: #{ values: [..] }`, `temperature_setpoint_hold: true` (or `#{ configure: #{ skip: true } }`), `temperature_setpoint_hold_duration: true`. `fanMode: [..]` → `fan_mode: [..]` (`hvacFanCtrl`), `acLouverPosition: {values}` → `ac_louver_position: #{ values: [..] }`. The setpoint change source is not ported: the script fails with "thermostat: option '..' is not supported yet" |
| `m.forcePowerSource({powerSource: "Battery"})` | `force_power_source("Battery")` |
| `m.quirkCheckinInterval("1_HOUR")` | `quirk_checkin_interval("1_HOUR")` (or seconds) |
| `m.quirkAddEndpointCluster({endpointID, inputClusters, outputClusters})` | `quirk_add_endpoint_cluster(#{ endpoint_id: 1, input_clusters: [..], output_clusters: [..] })` |
| `m.poll({key, defaultIntervalSeconds, poll, option, optionKey})` | without `option`: `poll: #{ interval: 5, actions: [..] }` (fixed interval); with one: `extend(#{ options: [<option expose>], poll: #{ interval: 60, option: "<optionKey or key_poll_interval>", actions: [..] } })`. The `poll` function's requests are the actions (`try { } catch { }` → `zcl::optional(..)`). A poll stops at its first failed action (the next tick runs again) and never runs for a disabled device |
| `m.reconfigureReportingsOnDeviceAnnounce()` (or the same loop written in a definition's `onEvent`) | `reconfigure_reportings_on_device_announce()`: on every announce the recorded reportings are configured again, stopping at the first failure. The loop over one endpoint (`for (const c of endpoint.configuredReportings) await endpoint.configureReporting(..)`) among other steps is `zcl::restore_reporting(endpoint)` (`zcl::restore_reporting()` for every endpoint): the reportings recorded when the step runs |
| `m.lock({pinCodeCount, endpointNames, readPinCodeOnProgrammingEvent})` | `lock(#{ pin_code_count: 30, endpoint_names: [..], read_pin_code_on_programming_event: true })`: the lock converters below, the lock / pincode / action exposes, lockState reporting; `read_pin_code_on_programming_event` asks for the pincode of a programming event's user (`fz.lock_programming_event_read_pincode`, a responder). Generated definitions get it for closuresDoorLock (`numOfPinUsersSupported` from the cache, else 50) |
| `m.iasArmCommandDefaultResponse()` / `m.iasGetPanelStatusResponse()` | `ias_arm_command_default_response()` / `ias_get_panel_status_response()` (the panel status `tz::arm_mode()` stored) |
| `m.pollControl({longPollInterval, checkinInterval, endpointId})` | `poll_control(#{ long_poll_interval: 1200, checkin_interval: 13200, endpoint_id: 1 })` (at configure and on every announce, failures ignored) |
| `m.lightingBallast()` | `lighting_ballast()` |
| `m.text({name, cluster, attribute, validate, ...})` | `text(#{ name, cluster, attribute, description, access, validate: |value, meta| { assert_string(value); if value.len() > 14 { throw "Length of text is greater than 14"; } } })`: herdsman calls `validate(value)` before the write and a set without one fails ("validate is not a function"). `assert_string(value)` without a property says "Value is not a string" |
| `reporting: {min, max, change: null}` | `reporting: #{ min, max, change: () }`: a null reportable change, recorded as herdsman does |
| A local wrapper changing the exposes of an `m.*` result (`climateExpose.withSystemMode(..)`, `extend.exposes.push(..)`) | `without_exposes(ext)` then `extend(#{ exposes: [..] })` with the changed list, in herdsman's order (`crates/devices/definitions/elko/base/local.rhai`) |
| `ext.exposes.find((e) => e.name === name)?.withLabel(label)` on an `m.*` result | `with_labels(ext, #{ voltage: "Voltage - Phase A", .. })`: a name the extend doesn't expose is skipped (`crates/devices/definitions/nodon/sem_4_3_20.rhai`) |
| `m.forceDeviceType({type: "Router"})` | `device_type: "Router"` (definition key) |

`access` in extends takes a string (`"STATE"`, `"STATE_GET"`, `"ALL"`, ...) or `access::*`.
Data type names (herdsman's `Zcl.DataType` in lower snake case, `data_type_from_name` in `src/protocol/zcl/types.rs`):
`bool`, `data8`, `bitmap8/16/32`, `uint8/16/24/32/48`, `int8/16/24/32`, `enum8/16`, `single`,
`double`, `octet_str`, `char_str`, `ieee_addr`. Others need Rust support.

## 4. Vendor modules

* **Tuya**: `tuya::weather_forecast(#{ include_current_weather, number_of_forecast_days, correct_for_negative_values, weather_condition_map: #{ sunny: 100, .. } })` (`tuyaWeatherForecast`: `temperature_N` / `humidity_N` / `condition_N` sets and the answer to `tuyaWeatherRequest`; herdsman's buffer fits only 3 days; `reply_format: "requestSequence"` echoes the request's sequence prefix, as `replyFormat`),
  `tuya::base(#{ time_start: "1970" | "2000" | "off", force_time_updates, query_on_configure, bind_basic_on_configure })`
  (`tuya.modernExtend.tuyaBase`: time sync, gateway status, configure steps, `tuyaFirmwareId` /
  `tuya.fz.mcu_version`; `query_on_device_announce`, `query_interval_seconds` below),
  **`tuyaBase({dp: true})` + `meta.tuyaDatapoints`** → `tuya::datapoints([[dp, "key", converter, #{ optimistic: false, skip: "state_on_and_brightness_present" }], ...])`
  (`skip: tuya.skip.stateOnAndBrightnessPresent`; `meta.tuyaSendCommand: "sendData"` →
  `tuya::datapoints([...], #{ send_command: "sendData" })`; a `null` converter is `()`)
  in `extend` (native `tuya.fz.datapoints` / `tuya.tz.datapoints`). Converters: herdsman's
  `tuya.valueConverter.<name>` as a string (`"raw"`, `"divideBy10"`, `"trueFalseEnum0"`, `"onOff"`,
  `"batteryState"`, `"threshold"` .. `"threshold_8"`, `"phaseVariant4"`, `"inchingSwitch2"`, ...; see
  `ValueConverter::named` in `crates/devices/src/vendors/tuya/value_converters.rs`),
  `valueConverterBasic.lookup({a: tuya.enum(0), b: true, c: 1})` → `#{ lookup: #{ a: tuya::enum_(0), b: true, c: 1 } }`
  (a Rhai map sorts its keys: `#{ lookup: [["b", true], ["a", tuya::enum_(0)]] }` keeps herdsman's
  order, which names the first key of a value and the keys of herdsman's "not allowed" error)
  (`lookup(map, "unknown")` → `#{ lookup: #{..}, fallback: "unknown" }`; a lookup that is a function
  picks its table by `when` cases, tried in order, `lookup` when none matches, in both directions:
  `lookup((options) => options.invert_cover ? {a} : {b})` → `#{ lookup: b, when: [#{ option:
  "invert_cover", lookup: a }] }`, `lookup((_, device) => device.manufacturerName === "x" ? {a} :
  {b})` → `#{ lookup: b, when: [#{ device: #{ manufacturer_name: ["x"] }, lookup: a }] }` (a device
  condition, see below)),
  `thermostatSystemModeAndPresetMap({fromMap, toMap})` → `#{ mode_map: #{ from: #{ "0": #{ running_mode,
  system_mode, preset } }, to: #{ eco: tuya::enum_(3) } } }`, `inverse` is `"trueFalseInvert"`,
  `valueConverterBasic.divideBy(n)` → `#{ divide_by: n }`, `multiplyBy(n)` → `#{ multiply_by: n }`,
  `scale(a, b, c, d)` → `#{ scale: [a, b, c, d] }`, `trueFalse(n)` → `#{ true_false: n }`,
  `valueConverter.static(v)` → `#{ static_value: v }`, `valueConverterBasic.thresholdBlocks([[4, "leakage"], ..])` → `#{ threshold_blocks: [[4, "leakage"], ..] }`, `valueConverter.utf8String` → `"utf8String"`, the inline hex UTF-8 name pair of the M8Pro / M9Pro
  switches → `#{ hex_utf8: true }` (`#{ hex_utf8: 8 }` when written truncated), Zemismart's inline
  `TextDecoder` / `TextEncoder` name pair → `#{ utf8_bytes: 12 }` and its `fromCharCode` / `charCodeAt`
  pair → `#{ char_codes: 12 }` (12 is the `slice(0, n)` length). Inline `from` / `to` functions that are
  one side of a converter → `#{ from: c, to: c }` with either side left out: `(v) => v` is `"raw"`,
  `(v) => v / n` (from) and `(v) => v * n` (to) are `#{ divide_by: n }`; a missing side neither
  publishes nor sets, as in herdsman. Any other inline side is a closure: `from: |v, meta| ..` returns the
  state value (a map for a keyless entry), `to: |v, meta| ..` the datapoint value (bool, number, string,
  byte array, or `tuya::enum_(n)` for an enum); `()` is `undefined` (nothing published / nothing sent,
  the optimistic state still is). herdsman's `options` is `meta.options`, `meta.state` the device state;
  a `throw` fails the message or request. A `from` closure sees the message as `meta.msg`
  (`meta.msg.data.dpValues`, entries `#{ dp, datatype, data }`, `tuya::dp_value(entry)` for the
  value), for a datapoint that depends on another one of the same message. A `to` closure may
  return a list of actions (`[tuya::send_dp(..), ..]`) instead of a value, for a `to` that sends
  its datapoints itself. A `from` that also changes other state (`meta.state.x = ..`, `publish({x})`)
  returns `tuya::with_state(value, #{ x: .. })`: it publishes both, and later datapoints of the same
  message see `x` in `meta.state`. A closure can't call native converters (`fz::x().convert`), send
  or start timers: that part goes to a `responders` entry on the same datapoint (it runs after the
  converters, with the state before the message; see `giex/gx03.rhai`, `lidl/psbzs_a1.rhai`). A keyless `from` returning another converter's value under a
  key, `(v, meta, options, publish) => ({position: tuya.valueConverter.coverPosition.from(v, ..)})`,
  is `#{ from: "coverPosition", result_key: "position" }` (it publishes what the converter does, and
  can't be set). The Tuya translator takes the closures from its hand translations,
  `scripts/rhaiport/translations/`. Thermostats reporting power and mode apart (BAC-002-ALZB, E40, ..:
  the inline pair that joins datapoints 1 and 2 into `system_mode`, with the `expose_device_state`
  option) are `[1, "state", #{ power_state: "cool" }]` (the mode assumed until one is reported) and
  `[2, "system_mode", #{ powered_mode: ["cool", "heat", "fan_only"], fallback: "heat" }]` (the modes by
  number). Their weekly schedule is `[101, "schedule", #{ from: "weekSegments" }]` and
  `[202, "schedule_text", #{ to: "weekSegments" }]` (sent to 101); `ar331ProHolidayTimeConverter` is
  `"ar331ProHolidayTime"`, `PO_BOCO_ELEC_schedule(n)` `#{ pilot_wire_schedule_day: n }`,
  `PO_BOCO_ELEC_holiday` `"PO_BOCO_ELEC_holiday"`. The named lookups
  (`switchMode`, `lightType`, `coverAction`, ...) are generated into `value_lookups.rs`; `phaseVariant2WithPhase("a")` →
  `#{ phase_variant2_with_phase: "a" }`, a `null` key / converter → `()`. A converter that isn't
  available natively: leave its datapoint out of the table and handle it in a script
  `from_zigbee` / `to_zigbee` next to it (a custom `from` publishing later needs a `responders`
  entry with `zcl::timer`, see `crates/devices/definitions/nous/e12.rhai`). `tuya.fz.on_off_action` →
  `tuya::fz_on_off_action()` (genOnOff `commandTuyaAction`). `tuya.modernExtend.tuyaLedIndicator()` →
  `tuya::led_indicator()`.
  **`tuya.exposes.*`** → `tuya::exposes::*`, the name in snake case
  (`tuya.exposes.powerWithPhase("a").withEndpoint("l1")` →
  `tuya::exposes::power_with_phase("a").with_endpoint("l1")`; `switch()`, a Rhai keyword, is
  `switch_()`), for the entries herdsman's definitions use (`crates/devices/src/vendors/tuya/exposes.rs`).
  `...tuya.exposes.scheduleAllDays(ea.STATE_SET, "06:00/21.5")` →
  `tuya::exposes::schedule_all_days(access::STATE_SET, "06:00/21.5")`, a list of seven exposes that
  an exposes list takes in its place.
  **`tuya.modernExtend.tuyaOnOff({...})`** → `tuya::on_off(#{ endpoints, on_off_countdown,
  power_outage_memory, power_on_behavior2, power_on_behavior, switch_type, switch_type_button,
  backlight_mode_off_on, backlight_mode_off_normal_inverted, indicator_mode, child_lock,
  inching_switch, electrical_measurements: true | "ts011f" })` (camelCase → snake_case). A
  manufacturer predicate `(m) => [..].includes(m)` / `m === ".."` is `#{ if_manufacturer: [..] }`,
  `(m) => ![..].includes(m)` / `m !== ".."` is `#{ unless_manufacturer: [..] }` (exposes per device,
  converters always). Not ported: `powerOnBehavior3`, `switchTypeCurtain`,
  `backlightModeLowMediumHigh`, `indicatorModeNoneRelayPos`, `switchMode`.
  `tuya.fz.TS011F_electrical_measurement` → `electrical_measurements: "ts011f"` or
  `electricity_meter(#{ fz_electrical_measurement: tuya::ts011f_electrical_measurement() })`;
  `tuya.fz.power_outage_memory` / `switch_type`, `tuya.tz.power_on_behavior_1` / `switch_type` →
  `tuya::fz_power_outage_memory()`, `tuya::fz_switch_type()`, `tuya::tz_power_on_behavior_1()`,
  `tuya::tz_switch_type()`; `tuya.clusters.addTuyaCommonPrivateCluster()` →
  `tuya::common_private_cluster()`. `electricityMeasurementPoll({metering: (device) => ...})` takes a
  bool or a device condition: `tuya::electricity_measurement_poll(#{ metering: #{ app_version: [100], sw_build_id: [".."] } })`;
  its `optionDescription` is `option_description: ".."`.
  `tuya::base()` adds the `manuSpecificTuya2` / `manuSpecificTuya3` clusters like herdsman.
  `tuyaBase({queryOnDeviceAnnounce, queryIntervalSeconds})` → `tuya::base(#{ query_on_device_announce: true
  (or a device condition), query_interval_seconds: N })`: a `dataQuery` when the device announces itself / periodically.
  A definition's own `onEvent` `deviceAnnounce` actions go to `on_device_announce: [actions]`.
  `meta: {disableDefaultResponse: true}` → `disable_default_response: true` (cluster commands of `/set`
  set the frame bit and don't wait for a default response; writes already do, as in herdsman).
  `meta: {timeout: 30000}` → `timeout: 30000` (the requests of the converters calling herdsman's
  `utils.getOptions` wait that long for their response: the generic `write`, `command`, `reset`,
  and `identify`; a native converter says so with `ToZigbee::with_meta_options`).
  When herdsman's `disableDefaultResponse` or `supportsEnhancedHue` is a function of the device, the
  key takes a device condition: `(entity) => !!entity.getDevice().getEndpoint(12)` →
  `disable_default_response: #{ endpoint: [12] }`, `(entity) =>
  !entity.getDevice().getEndpoint(1).inputClusters.includes(2821)` → `supports_enhanced_hue: #{
  not: true, input_cluster: [[1, 2821]] }` (a group uses it when all its members' definitions
  agree, herdsman's `allEqual`). A **device condition** holds when any listed value is the device's:
  `manufacturer_name: [..]`, `app_version: [..]`, `sw_build_id: [..]`, `endpoint: [ids]` (the
  device has one of them), `input_cluster: [[endpoint, cluster]]`, `power_source: [..]` (a missing
  one is "Unknown"), `type: ["Router" | "EndDevice"]`; `all: true` requires every listed
  key, `any: [conditions]` adds alternatives, `not: true` negates the whole.
  `meta: {disableActionGroup: true}` → `disable_action_group: true` (no `action_group` for commands
  sent to a group).
  `meta: {omitOptionalLevelAndColorParams: true}` → `omit_optional_level_and_color_params: true`
  (the light converters send level / color commands without `optionsMask` / `optionsOverride`).
  `meta: {publishDuplicateTransaction: true}` → `publish_duplicate_transaction: true` (converters and
  `already_processed(msg, meta)` never drop a repeated transaction number).
  `meta: {pinCodeCount: 30}` → `pin_code_count: 30` (the users `tz::pincode_lock()` /
  `tz::lock_userstatus()` accept, and how many a get without a user asks for).
  `meta: {separateWhite: true}` → `separate_white: true` (`tuya::fz/tz_tuya_light_wz5()`: the
  white channel's level is `white_brightness`, `brightness` goes with the color). These meta keys also
  work in a local `extend(#{..})`; the first extend setting one wins, the definition's own value
  over all.
  `tuya::light(#{ color_temp: #{ range }, color: true, do_not_disturb: true, color_power_on_behavior: true,
  power_on_behavior: false, switch_type: false, min_brightness: "none" | "attribute" | "command" })`
  (`tuyaLight`; `endpoint_names` and `homeassistant` as for `light`), `tuya::tz_do_not_disturb()`.
  TS110E dimmers: `tuya::fz_ts110e()`, `tuya::fz_ts110e_light_type()`, `tuya::fz_ts110e_switch_type()`,
  `tuya::tz_ts110e_onoff_brightness()`, `tuya::tz_ts110e_options()`, `tuya::tz_ts110e_light_onoff_brightness()`.
  LED controllers: `tuya::fz_led_controller()`, `tuya::tz_led_controller()`, `tuya::tz_led_control()`,
  `tuya::tz_local_led_control()` (`tzLocal.led_control` of `devices/tuya.ts`, WZ5_dim_2);
  TS0504B's white handling `tuya::tz_ts0504b_color()`. Covers: `tuya::cover_cluster()`
  (`addTuyaClosuresWindowCoveringCluster`), `tuya::cover_switch_type()` (`tuyaCoverSwitchType`),
  `tuya::fz_cover_options()`, `tuya::fz_cover_options_2()`, `tuya::fz_backlight_mode_off_on()`,
  `tuya::fz_switch_type_curtain()`, `tuya::tz_cover_calibration()`, `tuya::tz_cover_reversal()`,
  `tuya::tz_moes_cover_calibration()`, `tuya::tz_switch_type_curtain()`; TS130F:
  `tuya::ts130f()`, `tuya::fz_ts130f_cover_position(#{ cover_inverted: true })`,
  `tuya::tz_ts130f_cover_position(#{ cover_inverted: true })`; QS-Zigbee-C03's position
  correction (lonsonho.ts `qsZigbeeC03Fz` / `qsZigbeeC03Tz`) `tuya::qs_zigbee_c03_cover(#{ .. })`
  in `extend`. TS0301_dual_rail's `tzLocal.dualRailDatapoints` is `tuya::dual_rail_datapoints([..])`,
  in place of `tuya::datapoints`. The legacy datapoint cover
  (`fromZigbee: [legacy.fromZigbee.tuya_cover]`, `toZigbee: [legacy.toZigbee.tuya_cover_control,
  legacy.toZigbee.tuya_cover_options]`, with its 3 s `running` timer) is `tuya::legacy_cover()`
  in `extend`; `crates/devices/definitions/tuya/ts0601_cover_1.rhai` is an example. Its parts, for definitions listing
  only some: `tuya::fz_legacy_cover()` (in `from_zigbee`, with the timer), `tuya::tz_legacy_cover_control()`,
  `tuya::tz_legacy_cover_options()`; for a legacy cover converter of its own,
  `tuya::legacy_cover_inverted(manufacturer)` (`isCoverInverted`) and
  `tuya::legacy_cover_state_enums(manufacturer)` (`getCoverStateEnums`, `#{ close, open, stop }`).
  A value datapoint that a legacy converter sends (legacy.ts `sendDataPointValue`) is
  `tuya::send_dp(dp, tuya::DP_VALUE, value, #{ legacy: true })`: legacy.ts cuts the hexadecimal
  text of the number into its bytes, without rounding (-5 is sent as `[0, 0, 0, 251]`). Other
  legacy datapoint converters (lib/legacy.ts):
  `legacy.fz.tuya_switch` / `legacy.tz.tuya_switch_state` → `tuya::fz_legacy_switch()` /
  `tuya::tz_legacy_switch_state()` (gangs `l1`..`l6` on datapoints 1..6 with `multi_endpoint`),
  `legacy.fz/tz.moes_switch` → `tuya::fz_moes_switch()` / `tuya::tz_moes_switch()`,
  `legacy.fz.tuya_water_leak` → `tuya::fz_water_leak()`, `legacy.fz/tz.nous_lcd_temperature_humidity_sensor` → `tuya::fz_nous_lcd_sensor()` / `tuya::tz_nous_lcd_sensor()`, `legacy.fz.TS0222` → `tuya::fz_ts0222()`,
  `legacy.fz.tuya_air_quality` → `tuya::fz_air_quality()`, `legacy.fz.tuya_dinrail_switch` →
  `tuya::fz_dinrail_switch()`, `legacy.fz.tuya_dimmer` / `legacy.tz.tuya_dimmer_state` /
  `legacy.tz.tuya_dimmer_level` → `tuya::fz_tuya_dimmer()` / `tuya::tz_tuya_dimmer_state()` /
  `tuya::tz_tuya_dimmer_level()`, `legacy.fz/tz.tuya_light_wz5` → `tuya::fz_tuya_light_wz5()` /
  `tuya::tz_tuya_light_wz5()`, `legacy.fz/tz.ZB006X_settings` → `tuya::fz_zb006x_settings()` /
  `tuya::tz_zb006x_settings()`, `legacy.tz.tuya_data_point_test` → `tuya::tz_data_point_test()` (key
  `tuya_data_point_test`, value `"<type>,<dp>,<data>"`; also the datapoint discovery of
  docs/device-support/support-new-devices.md). Legacy thermostats (`vendors/tuya/legacy/thermostat/`): herdsman's
  definition meta becomes the converters' argument, a map rhaiport fills in.
  `legacy.fz.tuya_thermostat` → `tuya::fz_tuya_thermostat(#{ presets: #{ 0: "away", .. },
  system_modes: #{ .. }, preset_to_system_mode: #{ .. } })` (`tuyaThermostatPreset`,
  `tuyaThermostatSystemMode`, `tuyaThermostatPresetToSystemMode`); the same map goes to
  `tuya::tz_tuya_thermostat_system_mode` / `_force_to_mode` / `_preset` / `_away_mode`. The other
  `legacy.tz.tuya_thermostat_*` are `tuya::tz_tuya_thermostat_*()` with the same name
  (`siterwell_thermostat_window_detection` too). `legacy.fz.tuya_thermostat_weekly_schedule_2` /
  `legacy.tz.tuya_thermostat_weekly_schedule` → `tuya::fz_weekly_schedule(m)` /
  `tuya::tz_weekly_schedule(m)` with `m = #{ max_transitions, supported_modes: [..], first_day_dp,
  conversion: "saswell" }` (`thermostat.weeklySchedule*`). The families of one device each keep
  herdsman's names, `legacy.fz.X` → `tuya::fz_X()`, `legacy.tz.X` → `tuya::tz_X()`: `etop_thermostat*`,
  `saswell_thermostat*`, `evanell_thermostat*`, `zs_thermostat*`, `woox_*` (the day schedules are
  `tuya::tz_woox_schedule("monday_schedule")`, which only log), `x5h_thermostat` (its
  `fz_x5h_thermostat()` carries the factory reset timer, like `fz_legacy_cover()`), `hy_thermostat`;
  `moesS_thermostat*` → `tuya::fz/tz_moes_s_thermostat*()` in snake case
  (`moesS_thermostat_boostHeatingCountdownTimeSet` → `tz_moes_s_thermostat_boost_heating_countdown_time_set`,
  `moesS_thermostat_moesSecoMode` → `tz_moes_s_thermostat_eco_mode`). Local converters of `devices/tuya.ts` used by several definitions
  are in the base module `crates/devices/definitions/tuya/base/local.rhai` (section 5, "Shared code"; rhaiport maps
  them and adds `import "local";`): `fzLocal.TS0201_battery` → `local::fz_ts0201_battery()`,
  `fzLocal.ZM35HQ_attr` / `tzLocal.ZM35HQ_attr` → `local::fz_zm35hq_attr()` /
  `local::tz_zm35hq_attr()`, `fzLocal.scenes_recall_scene_65029` →
  `local::fz_scenes_recall_scene_65029()`, `fzLocal.TS0726_action` / `tzLocal.TS0726_switch_mode`
  → `local::fz_ts0726_action()` / `local::tz_ts0726_switch_mode()`. Datapoint covers / thermostats use
  the named converters (`coverPosition`, `coverPositionInverted`, `setLimit`,
  `tubularMotorDirection`, `localTemperatureCalibration`, `localTemperatureCalibration_256`,
  `thermostatScheduleDayMultiDP`, `thermostatScheduleDaySingleDP` (TV02, reads `working_day` from the
  state), `thermostatScheduleDayMultiDP_TRV602Z` (`#{ trv602z_schedule_day: n }` for
  `..._WithDayNumber(n)`), `thermostatScheduleDayMultiDP_TRV603WZ`, `thermostatSchedule` (base64
  in a string datapoint), `thermostatHolidayStartStopUnixTS`, `ZWT198_schedule` (sends datapoint 109 whatever its entry's,
  as herdsman's `to`), `waterConsumption`, `errorOrBatteryLow`) and `#{ schedule_day: n,
  transitions: 4 }` (also `thermostatScheduleDayMultiDPWithTransitionCount(n)` with day 0; herdsman's
  `{scale, minTemperature, maxTemperature}` are `scale`, `min_temperature`, `max_temperature` in
  the same map; inside a closure `tuya::schedule_day_to(v, #{ day, transitions, scale, .. })`
  returns the bytes and `tuya::schedule_day_from(bytes, #{ .. })` the text, as HHST001 does), `#{ system_mode_and_preset:
  "preset" | "system_mode" }`, `#{ tv02_preset: true }`. Light definition meta goes into the light's arguments:
  `move_to_level_with_on_off_disable` (a bool, or a device condition such as
  `#{ manufacturer_name: [..] }` when herdsman's meta is a function of the device),
  `no_off_transition_when_off`, and `color: #{ apply_red_fix: true }`. A definition that also lists
  `tz.light_onoff_brightness` (or the TS0505B transition fix) needs the same meta there. `tuya::electricity_measurement_poll(#{ electrical_measurement: true, metering: false })`.
  Datapoints: `msg.data.dpValues` (array of `#{ dp, datatype, data }`), `tuya::dp_value(dp_value)`
  (= `tuya.getDataValue`), `tuya::send_dp(dp, tuya::DP_BOOL | DP_VALUE | DP_ENUM | DP_STRING | DP_RAW | DP_BITMAP, value)`
  (= `tuya.sendDataPoint*`), with a fourth argument `#{ send_command: "sendData" }` for herdsman's
  `cmd` argument (`"dataRequest"` is the default) and `seq: n` for its `seq`.
  `tuya.sendDataPoints(entity, [dpValue..], "dataRequest")` (several datapoints in one frame) →
  `tuya::send_dps([[dp, datatype, value], ..])` (with `dataRequest`). `tuya::sync_time()`: a device's own `mcuSyncTime` answer (UTC and
  local time since 1970, `disableDefaultResponse`). A local converter repacking several settings into
  one raw datapoint reads the others from `meta.state`, like `crates/devices/definitions/tuya/ts0601_rcbo.rhai`.
  **Datapoint extends** (`getHandlersForDP`: fromZigbee on `manuSpecificTuya` per datapoint, the key
  `name` or `name_<endpoint>`, toZigbee for `[name]` on the endpoint, sequence 1, `meta.tuyaSendCommand`):
  `tuya.modernExtend.dpEnumLookup({name, dp, type, lookup, description, readOnly, endpoint, expose, skip})`
  → `tuya::dp_enum_lookup(#{ name, dp, type, lookup: #{ a: 0 }, description, read_only, endpoint, expose,
  skip, send_command })` (a Rhai map is sorted: pass `expose` when herdsman's lookup order isn't),
  `dpBinary({valueOn, valueOff, ..})` → `tuya::dp_binary(#{ value_on: ["ON", true], value_off: ["OFF", false], .. })`,
  `dpNumeric({unit, valueMin, valueMax, valueStep, scale, ..})` → `tuya::dp_numeric(#{ unit, value_min,
  value_max, value_step, scale: [a, b, c, d] | n, .. })`, `dpLight({state, brightness, min, max,
  colorTemp, endpoint})` → `tuya::dp_light(#{ state: #{ dp, type, value_on, value_off, skip }, brightness:
  #{ dp, type, scale }, min, max, color_temp: #{ range: [a, b], dp, type, scale }, endpoint })`; the presets
  `dpOnOff`, `dpBattery`, `dpTemperature`, ... are these with herdsman's arguments. A device file's own
  `getHandlersForDP(name, dp, type, {from, to}, readOnly, skip, endpoint)` with its expose →
  `tuya::dp_handlers(#{ name, dp, type, endpoint, expose, from: |v, meta| .., to: |v, meta| .., read_only, skip })`
  (closures as in a datapoint table entry; `crates/devices/definitions/zemismart/zmd_208_2.rhai`).
  `tuya.combineActions([..])` → `tuya::combine_actions([..])` (one `action` expose of every action).
  `tuya.tuyaOnOffActionLegacy({actions, endpointNames})` → `tuya::on_off_action_legacy(#{ actions,
  endpoint_names })`. Converters: `tuya.fz.operation_mode` / `tuya.tz.operation_mode` →
  `tuya::fz_operation_mode()` / `tuya::tz_operation_mode()`, `tuya.fz.multi_action` →
  `tuya::fz_multi_action()`, `tuya.fz.switch_scene` → `tuya::fz_switch_scene()`,
  `tuya.fz.backlight_mode_low_medium_high` → `tuya::fz_backlight_mode_low_medium_high()`, the TS0216
  siren `tuya.fz.ts0216_siren`, `tuya.tz.ts0216_alarm` / `ts0216_duration` / `ts0216_volume` →
  `tuya::fz_ts0216_siren()`, `tuya::tz_ts0216_alarm()`, ... A datapoint extend with another inline
  converter: write `exposes` + a `from_zigbee` on `manuSpecificTuya` (`types: ["commandDataResponse",
  "commandDataReport"]`) + a `to_zigbee` sending datapoints, like `crates/devices/definitions/giex/qt06_2.rhai` or
  `crates/devices/definitions/mumubiz/base/local.rhai`.
* **SONOFF / eWeLink**: `sonoff::ewelink_cluster()`, `sonoff::CLUSTER` (`customClusterEwelink`),
  `sonoff::MANUFACTURER_CODE`, `sonoff::external_switch_trigger_mode(#{ values, endpoint_names })`,
  `sonoff::inching_control_set(#{ endpoint_names, max_time })`,
  `sonoff::external_switch_actions(#{ min_version, model_id })`, `sonoff::ewelink_battery()` /
  `sonoff::ewelink_action()` (`ewelinkBattery()` / `ewelinkAction()`),
  `sonoff::detach_relay_mode_control(n)`, `sonoff::detach_relay_action_event()`,
  `sonoff::programmable_stepper_sequence(["1", ...])`, `sonoff::temperature_humidity_calculated_values()`,
  `sonoff::fault_code_mini_zb1gs()`, `sonoff::fault_code_mini_zb1gsp(#{ has_switch })`,
  `sonoff::occupancy_zone_enable(zones, step, merge_first_two)`, `sonoff::spatial_learning()`,
  `sonoff::weekly_schedule()` (`sonoffExtend.weeklySchedule()`, TRVZB).
  TRV-ZBT / TP-WGZBA / TRV-ZBL (`sonoffExtend.trvzbt*` / `tpWgzba*`): the shared parts take the
  panel, `"TRV-ZBT"` or `"TP-WGZBA"`: `sonoff::thermostat_weekly_schedule(panel)`,
  `sonoff::thermostat_read_schedule_on_configure(panel)`, `sonoff::thermostat_temporary_mode(panel)`,
  `sonoff::thermostat_temperature_control_history(panel)`, `sonoff::thermostat_hvac_notification(panel)`,
  `sonoff::remote_temperature_source(panel)`; TRV only: `sonoff::trvzbt_fault_code()`,
  `sonoff::motor_travel_calibration_status()`, `sonoff::trvzbt_bluetooth_pairing()`,
  `sonoff::trvzbt_remote_temperature_linkage()`; panel only: `sonoff::tp_wgzba_temperature_hysteresis()`,
  `sonoff::tp_wgzba_relay_output()`, `sonoff::tp_wgzba_factory_reset()`, `sonoff::tp_wgzba_ntc_temperature()`,
  `sonoff::tp_wgzba_time_period(key, attribute, description)` (`screenNightModePeriod` /
  `radarDoNotDisturbPeriod`).
  SWV-ZF / SWV-ZN irrigation (`sonoffExtend.*`, `endpoint_names` = herdsman's optional
  `endpointNames`): `sonoff::valve_abnormal_state(#{ dual_channel })`, `sonoff::water_flow_unit()`,
  `sonoff::manual_default_settings(#{ has_flow_meter })`,
  `sonoff::irrigation_plan_settings_and_report(#{ has_flow_meter, endpoint_names })`,
  `sonoff::irrigation_plan_remove(#{ endpoint_names })`, `sonoff::irrigation_plan_removed_report(#{ endpoint_names })`,
  `sonoff::irrigation_schedule_status(#{ has_flow_meter, endpoint_names })`, `sonoff::rain_delay()`,
  `sonoff::rain_delay_end_datetime()`, `sonoff::seasonal_watering_adjustment()`,
  `sonoff::valve_alarm_settings()`, `sonoff::read_swvzf_record(#{ has_flow_meter, dual_channel })`,
  `sonoff::swvzn_gen_time_compat_response()` (genTime read responses with DST start / end 0).
  Power monitoring plugs: `sonoff::overload_protection(power_max, current_max)` (decodes 0x7003
  from `msg.meta.rawData`), `sonoff::read_consumption_record()` (`readConsumptionRecord(
  "customClusterEwelink", "readRecord")`), `sonoff::read_record_with_multi_consumption(#{ with_cost })`,
  `sonoff::clear_consumption_history()`, `sonoff::local_fast_scene_configuration(#{ has_switch })`,
  `fzLocal.on_off_clear_electricity` → `sonoff::fz_on_off_clear_electricity()`, S61SZBTPB's
  `total_energy_consumption` fzConvert → `sonoff::fz_total_energy_consumption()`,
  `readAttributesInBatches(cluster, attrs, ep)` → `sonoff::read_attributes_in_batches(cluster, [attrs])`
  (wrap in `zcl::for_endpoints([1], [...])` for a fixed endpoint). `signedInt32MilliToValue(v)` is
  `(if v > 0x7fffffff { v - 0x100000000 } else { v }) / 1000.0` in Rhai.
  Firmware gates (`featureGates`, `firmwareSupportFeaturesVersion(version, type, {modelID})`):
  `sonoff::when_firmware(extend, "1.0.19", #{ type: "higher" | "lower", model_id, expose_on_dummy })`
  (`withConditionalExpose`), `sonoff::when_firmware_values(extend, [gated values], version, #{..})`
  (`withConditionalEnumValues`), and in configure `sonoff::if_firmware(version, #{..}, [actions])`
  or `sonoff::if_firmware(version, #{..}, [actions], [otherwise])` (an unknown firmware fails both
  `higher` and `lower`, so `if (!gate(device))` needs the `otherwise` list).
* **Philips** (`lib/philips.ts`): buttons, wall switch and motion sensor converters in `philips/base/local.rhai`;
  native `philips::contact_reads()` (the gets of `philips.m.contact()`).
* **IKEA** (`lib/ikea.ts`): `ikea::configure_styrbar()`, `ikea::handle_app_version_read_request()`, the remotes' clicks in
  `ikea/base/local.rhai`, `ikea::battery()` (`ikeaBattery()`: percentage halved except firmware that reports 100 %), `ikea::configure_gen_poll_ctrl()` / `configure_gen_poll_ctrl(endpoint)` (`ikeaConfigureGenPollCtrl`: check-in interval 172800 on firmware 24+), `ikea::configure_remote()` (`ikeaConfigureRemote`: genOnOff bound to the coordinator from firmware 2.3.075, else to group 901, which the bind creates), `ikea::smart_plug_led_enable()` (`smartPlugLedEnable`: "Led disable" below firmware 2.4.25), `ikea::dots_click(#{ endpoint_names, dots_prefix })` (`ikeaDotsClick`: raw frames of cluster 64639 and `tradfriButton` commands); the base module `crates/devices/definitions/ikea/base/local.rhai` has `gen_scenes_cluster()` (`addIkeaGenScenesCluster`) and `bilresa_double()` (`ikeaBilresaDouble`). Not ported: `tradfriOccupancy`
* **Legrand / BTicino** (`lib/legrand.ts`): clusters `legrand::devices_cluster()`, `devices2_cluster()`, `devices3_cluster()`, `closures_window_covering_cluster()`, `ha_electrical_measurement_cluster()` (`legrandExtend.*`); `legrand::fz_cluster_fc01()`, `fz_binary_input_on_off()`, `fz_binary_input_moving()`, `fz_scenes()`, `fz_master_switch_center()`, `fz_power_alarm()`, `fz_pilot_wire_mode()` (`fzLegrand.*`), `legrand::stop_poll_on_checkin()` (a responder, allowed in `from_zigbee`); `legrand::tz_led_mode()`, `tz_identify()`, `tz_legrand_device_mode()`, `tz_auto_mode()`, `tz_pilot_wire_mode()`, `tz_power_alarm()` (`tzLegrand.*`); `legrand::read_initial_battery_state()` (the `readInitialBatteryState` onEvent, an extend); `legrand::MANUFACTURER_CODE`; `fzLegrand.greenpower` is the base module `crates/devices/definitions/legrand/base/green_power.rhai`. Not ported: covers, `light_state_device_mode_aware`
* **Develco / frient**: `develco::gen_basic_cluster()`, `ias_zone_cluster()`, `air_quality_cluster()`, `se_metering_cluster()` (`addCustomCluster*` / `addCustomDevelco*Cluster`), `develco::read_gen_basic_primary_versions()` (versions into the device's software build ID / hardware version), `develco::fault_status()`, `develco::battery_low_aa()`, `develco::air_quality()` (`airQuality`: the VOC level by the AQSZB-110 manual's table), `develco::custom_pulse_trigger(#{ endpoint_names })` (`customPulseTrigger`: `duration` kept in the state, `trigger: "press"` an `onWithTimedOff`; without endpoint names it exposes nothing, as herdsman's default `[]`), `develco::fz_metering()` (`develco.fz.metering`: `fz.metering` that drops messages with `currentSummDelivered === 0`; `electricity_meter(#{ fz_metering: develco::fz_metering() })`), `develco::MANUFACTURER_CODE`. `develco.temperature` / `deviceTemperature` / `currentSummation` / `pulseConfiguration` are `temperature` / `device_temperature` / `numeric` with Develco's defaults (rhaiport `DEVELCO_PRESETS`)
* **Yale** (base module `crates/devices/definitions/yale/base/local.rhai`, `import "local";`):
  `local::lock_extend(meta, lock_state_options, binds)` (`lockExtend`, arguments optional:
  `#{ battery: #{ dont_divide_percentage: true }, pin_code_count }`, `#{ max: 900 }` or `false`,
  the clusters to bind), `local::fz_ymc_action()`, `fz_solis_action()`, `fz_lia_action()`
  (`fzLocal.*`), `local::fz_yayrd256_alarm()` (YAYRD256HA2619's alarm converter, with the read of
  an unknown code). Not ported: the `manuSpecificAssaDoorLock` converters (ZYA-C4-MOD-S, needs B8)
* **Control4**: `control4_vibrant_light(#{..})` (`control4.ts` `vibrantLight(args)`: herdsman's light,
  `m.light`'s map, with the 0-100 `genLevelCtrl` of the Vibrant bulbs; `brightness_percent` mapped,
  a plain ON keeps the previous brightness).
  `control4::sr260_identity()` (the C4-SR260 remote's `customReadResponse`: its `genBasic` reads
  on endpoint 2 of the Control4 profile 0xC25D are answered with the coordinator's address from
  `meta.c4Coordinator`, which the script's configure sets with `zcl::set_device_meta(..)`).
* **NodOn** (`lib/nodon.ts`): `nodon::pilot_wire(configure_reporting)` (`nodonPilotWire(..)`: the
  `pilot_wire_mode` enum of `customClusterNodOnPilotWire`, its set, get and configure; the
  cluster itself comes from the script's `m.deviceAddCustomCluster`).
* **Zosung IR blasters** (`lib/zosung.ts`): clusters `zosung::ir_transmit_cluster()`, `ir_control_cluster()` (`zosungExtend.*`); `zosung::fz_send_ir_code_00()` .. `fz_send_ir_code_05()` (`fzZosung.*`: converters with a responder that answers the device, allowed in `from_zigbee`); `zosung::tz_ir_code_to_send()` (the `/set` waits until the device has the code, one transfer at a time over all devices), `zosung::tz_learn_ir_code()` (`tzZosung.*`). A local converter that changes the code first calls `zosung::tz_ir_code_to_send().convert_set(key, value, meta)` (`crates/devices/definitions/hobeian/zg_ir01.rhai`)
* **Somfy**: `somfy::glydea_window_covering()` (`glydeaWindowCovering`: `m.windowCovering({controls:
  ["lift"]})` whose converters drop the Glydea motor's spurious position 0 after a stop)
* **Sunricher**: `sunricher::external_switch_type()`, `sunricher::minimum_pwm()`, `sunricher::motor_control()` (`sunricher.extend.*`; `motorControl`: `calibrate` reads `windowCoveringMode` and writes bit 1), `sunricher::tz_set_model()` (`sunricher.tz.setModel`: writes `genBasic.modelId`), `sunricher::MANUFACTURER_CODE`; the Green Power switches' converter is the base module `crates/devices/definitions/sunricher/base/green_power.rhai`
* **Namron** (`namron.fromZigbee.*`, `namron.toZigbee.*`, also used by Slacky-DIY and Sunricher): `namron::fz_hvac_user_interface()`, `namron::fz_thermostat()`, `namron::tz_thermostat()`, `namron::tz_thermostat_child_lock()`.
* **Schneider Electric**: `schneider_electric::powertag()` (`fzLocal.schneider_powertag`, an extend: the PowerTag's 0xa1 reports and, when the frame sets `rxAfterTx`, its greenPower `response` acknowledgement through `Action::GreenPowerResponse`, sent after the state is published)
* **Shelly**: `shelly::custom_clusters()` (RPC 0xFC01 + Wi-Fi setup 0xFC02), `shelly::wifi_setup()`
  (`wifi_status` / `ip_address` / `dhcp_enabled` / `wifi_config`), `shelly::rpc(method, params)` →
  actions sending a JSON-RPC call (send only, the firmware can't answer over Zigbee),
  `shelly::PROFILE` (0xC001), `shelly::ENDPOINT` (239), `shelly::MANUFACTURER_CODE`.
  `shelly::device_endpoints(#{ sw1: 2 })` (`shellyDeviceEndpoints`),
  `shelly::switch_input_exposes(#{ sw1: 2 })`, `shelly::rpc_setup(["1LInputMode" | "1PMInputMode" |
  "2PMSwitchInputMode" | "PowerstripUI" | "PowerstripPowerOnBehavior"])` (`shellyRPCSetup`; other
  features fail to load), `fzLocal`: `shelly::fz_switch_inputs_events()`,
  `fz_switch_inputs_scene_events()`, `fz_one_switch_input_events()`,
  `fz_one_switch_input_scene_events()`, `fz_switch_input_type()`, `fz_momentary_toggle_binding()`;
  `tzLocal`: `shelly::tz_switch_input_type()`, `tz_momentary_toggle_binding()`.
* **Lumi / Aqara** (native, `crates/devices/src/vendors/lumi/`): `lumi.numericAttributes2Payload` is
  ported natively, with herdsman's model checks, so use these instead of Rhai converters:
  * `lumi::fz_basic(#{ voltage_to_percentage: #{ min, max } })` (`lumi_basic`),
    `lumi::fz_specific(..)` (`lumi_specific`), `lumi::fz_basic_raw(..)` (`lumi_basic_raw`). The map
    is the definition's `meta.battery` and may be left out (`lumi::fz_basic()`).
    `lumi::fz_specific` is an extend (it stays at its place in `from_zigbee`): its responder
    sends what herdsman's converter sends itself, ZNCLBL01LM's position read once the motor stops,
    the firmware version of keys 13 / 238 (ZNCLBL01LM, PS-S04D, TH-S04D) and CTP-R01's pending
    operation mode (`lumi::tz_cube_operation_mode()`, `lumi_cube_operation_mode`).
  * `lumi::fz_action()` (`lumi_action`), `lumi::fz_contact()`, `lumi::fz_power()`,
    `lumi::fz_temperature()`, `lumi::fz_on_off()`, `lumi::fz_action_analog()` (cubes),
    `lumi::fz_action_on()` / `fz_action_off()` / `fz_action_step()` / `fz_action_move()` /
    `fz_action_stop()` / `fz_action_step_color_temp()` / `fz_action_move_color_temp()` (Opple
    switches in command mode).
  * Converters with a responder (timers): `lumi::action_multistate()` (`lumi_action_multistate`,
    Opple 5 s release), `lumi::occupancy()`, `lumi::occupancy_illuminance()`,
    `lumi::illuminance()` and the generic `fz::occupancy_with_timeout()`. They are extends: put
    them in `from_zigbee:` at herdsman's position (the order decides which converter wins on the
    same cluster), which keeps the converter in place and adds its responder.
  * `lumi::fz_pressure()` (`lumi_pressure`), `fz::pressure()`.
  * toZigbee: `lumi::tz_detection_interval()`, `lumi::tz_motion_sensitivity()`,
    `lumi::tz_trigger_indicator()`, `lumi::tz_click_mode()` (`lumi_switch_click_mode`),
    `lumi::tz_operation_mode_opple()`, `lumi::tz_detection_period()`.
  * Extends: `lumi::prevent_reset()` (`lumiPreventReset()`), `lumi::prevent_leave()`,
    `lumi::zigbee_ota()` (`lumiZigbeeOTA()`; also set `ota: true`), `lumi::set_event_mode()`,
    `lumi::slider()`, `lumi::knob_rotation(#{ with_button_state, pressed_endpoint })`,
    `lumi::command_mode(#{ set_event_mode })`; smart panel: `lumi::fz_smart_panel()`,
    `lumi::tz_smart_panel()`; `lumi::manu_specific_cluster()` (`addManuSpecificLumiCluster`),
    FP1E buttons `lumi::fp1e_spatial_learning()`, `lumi::fp1e_restart_device()`. `lumi::indicator_light()`
    (`lumiIndicatorLight()`).
  * Curtains (ZNCLDJ11LM / 12LM / 14LM, ZNGZDJ11LM / 16LM, ZNJLBL01LM, ZNCLBL01LM with its
    terminal position bookkeeping; they branch on the model like herdsman): `lumi::fz_curtain_position()`, `fz_curtain_position_tilt()`, `fz_curtain_status()`,
    `fz_curtain_options()`, `lumi::tz_curtain_position_state()`, `tz_curtain_options()`,
    `tz_curtain_hand_open()`, `tz_curtain_reverse()`,
    `tz_curtain_limits_calibration_zncldj14lm()`, and the extend
    `lumi::read_position_on_report("genAnalogOutput" | "genMultistateOutput" | "genBasic")`
    (`lumiReadPositionOnReport`). The `lumiCurtain*` extends, `lumi_curtain_limits_calibration`
    and the C3's automatic calibration are the base module `crates/devices/definitions/aqara/base/curtain.rhai`
    (`import "curtain";`).
  * Modern extends with herdsman's arguments as a map (lookups as `[name, value]` pairs):
    `lumi::on_off(#{ power_outage_memory: "binary" | "enum", operation_mode, lock_relay,
    endpoint_names, device_temperature, power_outage_count })`, `lumi::action(#{ action_lookup,
    endpoint_names, button_lookup, extra_actions })`, `lumi::electricity_meter(#{ energy,
    voltage, current })`, and the preset `m.binary` / `m.enumLookup` / `m.numeric` ones:
    `lumi::power_outage_memory`, `power_on_behavior`, `operation_mode`, `lock_relay`,
    `flip_indicator_light`, `led_disabled_night`, `switch_mode`, `led_indicator`, `child_lock`,
    `multi_click`, `button_lock`, `overload_protection`, `switch_type`, `click_mode`, `power`
    (each takes an optional map overriding herdsman's arguments, e.g. `endpoint_name`).
  * Wall switch / plug toZigbee: `lumi::tz_switch_operation_mode_opple()`,
    `tz_switch_power_outage_memory()`, `tz_flip_indicator_light()`, `tz_led_disabled_night()`,
    `tz_switch_mode_switch()`, `tz_power()`, `tz_auto_off()`, `tz_overload_protection()`,
    `tz_socket_button_lock()`, `tz_button_switch_mode()`, `tz_switch_type()`, `tz_interlock()`,
    `tz_switch_operation_mode_basic(#{ get })` with `lumi::fz_operation_mode_basic()`.
  * W100 (TH-S04D): `lumi::w100_thermostat()`, `lumi::w100_specific()`, `lumi::external_sensor()`
    (`lumiExternalSensor()`), `lumi::fz_w100_temperature()`, `lumi::tz_w100_pmtsd()`,
    `lumi::tz_w100_mode()` and its configure `lumi::w100_configure_mode()`. W600 (WT-A03E):
    `lumi::w600_heartbeat()`, `w600_thermostat()`, `w600_external_temp_sensor()`, `w600_schedule()`,
    `w600_preset_temperature_table()`, `w600_weekly_schedule()`. FP400: `lumi::fp400_room()`,
    `fp400_areas()`, `fp400_native_zones()`, `fp400_zones_poll()`, and `lumi::fp400_from_room(extend)`
    for an extend read from the room's endpoint. ZNYB01LM: `lumi::bathroom_heater_t1()`.
  * Base modules of `crates/devices/definitions/aqara/base/`: `presence` (the FP300 / FP310
    extends, `hh:mm` times), `trv` (the thermostats' firmware version), `mcu` (the frames of
    attribute 0xFFF1: pet feeder, toilet).
  * `lumi::MANUFACTURER_CODE`, `lumi::parse_struct(bytes)` (the 0xF7 / 0xFF01 struct; an entry outside 0..255 is an error).

  `crates/devices/definitions/aqara/sp_euc01.rhai` still has its own Rhai port of the keys it reports. Not ported
  yet: the cover keys of `numericAttributes2Payload`, the other Lumi toZigbee converters and modern
  extends (`lumiClickMode`, `lumiOperationMode`, ...).

## 5. Converters

`delete msg.data.<attr>` in a converter listed before the others → `fz::remove_attributes(cluster,
types, ["attr", ..])`: the converters after it see the message without those attributes.

Native legacy converters: `fz::on_off()`, `fz::electrical_measurement()`, `fz::metering()` (power, energy, produced energy and the tier sums), `fz::meter_identification()`,
`fz::device_temperature()`, `fz::temperature()`, `fz::humidity()` (`tz::temperature()`, `tz::humidity()`: get only), `tz::occupancy_timeout()`, `fz::battery()` /
`fz::battery(#{ voltage_to_percentage, dont_divide_percentage })` (`voltage_to_percentage`: `#{ min, max }`
or `"3V_1500_2800"`), `fz::command_toggle()`, `fz::ias_occupancy_alarm_1()`, `fz::ias_contact_alarm_1()`,
`fz::ias_water_leak_alarm_1()` (and `..._report()` for `zoneStatus` attribute reports),
`fz::power_on_behavior()`, `fz::linkquality_from_basic()`, `fz::ewelink_action()`,
`fz::command_status_change_notification_action()`, `fz::identify()`, `fz::ias_smoke_alarm_1()`,
`fz::occupancy()` (motion start and stop, `no_occupancy_since` from the stop),
`fz::ias_occupancy_alarm_1_with_timeout()` (`occupancy_timeout`, default 90 s), the other IAS zone
status converters `fz::ias_no_alarm/siren/gas_alarm_2/occupancy_alarm_2/occupancy_only_alarm_2/
sos_alarm_2/alarm_only_alarm_1/carbon_monoxide_alarm_1_gas_alarm_2/gas_alarm_1/carbon_monoxide_alarm_1/
vibration_alarm_1()` (table in `converters/ias.rs`), `fz::ias_enroll()`,
`fz::ias_vibration_alarm_1_with_timeout()` (`vibration_timeout`), `fz::co2()`, `fz::soil_moisture()`, `fz::power_source()` (R7051's `ac_connected`, ZNCLBL01LM's `charging`),
`fz::occupancy_timeout()`, `fz::hw_version()`, `fz::command_on_state()` / `fz::command_off_state()`,
`fz::curtain_position_analog_output()` (`invert_cover`), `fz::on_off_force_multiendpoint()`,
`tz::identify()` (`identify_timeout` option), `tz::squawk()`, `tz::TYZB01_on_off()`,
`tz::thermostat_ac_louver_position()` (`tz.factory_reset` needs no entry: every definition has it) and
`fz::ias_ace_occupancy_with_timeout()` (keypad `getPanelStatus` as occupancy). Remote commands
(postfixed actions, `action_group`, duplicate frames dropped): `fz::command_on/off/off_with_effect/
recall/store/move_to_level/step/move/stop()` and the color commands `fz::command_move_color_temperature()`,
`command_step_color_temperature`, `command_enhanced_move_to_hue_and_saturation`,
`command_move_to_hue_and_saturation`, `command_step_hue`, `command_step_saturation`,
`command_color_loop_set`, `command_move_to_color_temp`, `command_move_to_color`, `command_move_hue`,
`command_move_to_saturation`, `command_move_to_hue`, `command_stop_move_step`. `tz::on_off()`, `tz::power_on_behavior()`,
Covers: `fz::cover_position_tilt(#{ cover_inverted, state_from_tilt })` (`meta.coverInverted` /
`coverStateFromTilt`), `tz::cover_state()`, `tz::cover_position_tilt(#{ cover_inverted, disable_report })`,
`tz::cover_mode()`; covers driven by level or on/off: `fz::cover_position_via_brightness()`,
`fz::cover_state_via_onoff()`, `tz::cover_via_brightness()`, and the remote commands
`fz::command_cover_open()` / `close` / `stop`. Fans: `fz::fan_speed()` / `tz::fan_speed()` (genLevelCtrl
`speed`). IAS ACE keypads: `fz::command_arm()`, `fz::command_arm_with_transaction()`,
`fz::command_emergency()`, `fz::command_panic()`, `tz::arm_mode()` (answers with the transaction of
the keypad's `arm`, else `panelStatusChanged`; stores the panel status per endpoint). Door locks
(closuresDoorLock): `fz::lock()`, `fz::lock_operation_event()`, `fz::lock_programming_event()`,
`fz::lock_programming_event_read_pincode()` (a responder, allowed in `from_zigbee`),
`fz::lock_set_pin_code_response()`, `fz::lock_pin_code_response()` (with the `expose_pin` option),
`fz::lock_user_status_response()`, `tz::lock()`, `tz::pincode_lock()`, `tz::lock_userstatus()`
(both need `pin_code_count`), `tz::lock_auto_relock_time()`, `tz::lock_sound_volume()`; exposes
`e::lock()`, `e::pincode()`, `e::lock_action()`, `e::lock_action_source_name()`,
`e::lock_action_user()`, `e::auto_relock_time()`, `e::sound_volume()`, `e::door_state()`,
option `e::expose_pin()`. Thermostats (hvacThermostat): `fz::thermostat(#{ dont_map_pi_heating_demand })`
(`meta.thermostat.dontMapPIHeatingDemand`), `tz::thermostat_local_temperature()`,
`tz::thermostat_local_temperature_calibration()`, `tz::thermostat_occupied_heating_setpoint()` (and
`unoccupied_heating` / `occupied_cooling` / `unoccupied_cooling`), `tz::thermostat_system_mode()`,
`tz::thermostat_running_state()`, `tz::thermostat_pi_heating_demand()`,
`tz::thermostat_control_sequence_of_operation()`; every other `tz.thermostat_<name>` of herdsman is
`tz::thermostat_<name>()` (`running_mode`, `outdoor_temperature`, `occupancy`, `keypad_lockout`,
`temperature_display_mode`, `min_heat_setpoint_limit` / `max_heat` / `min_cool` / `max_cool`,
`setpoint_raise_lower`, `temperature_setpoint_hold`, `temperature_setpoint_hold_duration`,
`remote_sensing`, `programming_operation_mode`, `relay_status_log`, `weekly_schedule`,
`clear_weekly_schedule`). `fz.thermostat_weekly_schedule`, `fz.hvac_user_interface`, `fz.fan` and
`tz.fan_mode` → `fz::thermostat_weekly_schedule()`, `fz::hvac_user_interface()`, `fz::fan()`,
`tz::fan_mode()`.
`tz::light_onoff_brightness(#{ transition_fix, turns_off_at_brightness1, move_to_level_with_on_off_disable, no_off_transition_when_off })`
(`move_to_level_with_on_off_disable` takes a bool or a device condition).
herdsman's other legacy light converters (definitions that list `tz.light_*` instead of
`m.light()`) are the native ones of the light extend: `tz::light_brightness_step()`,
`tz::light_color()`, `tz::light_colortemp()`, `tz::light_color_colortemp()` take the same options
map (the definition's `meta`: `turns_off_at_brightness1`, `supports_hue_and_saturation`,
`apply_red_fix`, ..), and `tz::light_colortemp_move()`, `tz::light_colortemp_step()`,
`tz::light_colortemp_startup()`, `tz::light_hue_saturation_move()`,
`tz::light_hue_saturation_step()`, `tz::light_color_mode()`, `tz::light_color_options()`,
`tz::effect()`, `fz::color_colortemp()`. `meta.supportsEnhancedHue` is the definition key
`supports_enhanced_hue: true`.

Script fromZigbee: herdsman `convert: (model, msg, publish, options, meta) => {...}` becomes

```rhai
#{ cluster: "genBasic", types: ["attributeReport", "readResponse"], options: [/* exposes */],
   convert: |msg, meta| #{ contact: msg.data.onOff == 0 } }
```

* `msg`: `#{ cluster, type, endpoint (number), endpoint_name, data, linkquality, tsn }`. Cluster commands arrive as
  `type: "command<Name>"` with herdsman's field names: genOnOff `commandOn/Off/Toggle`,
  closuresWindowCovering `commandUpOpen/DownClose/Stop`, genScenes
  `commandRecall/Store/Remove/RemoveAll` (`groupid`, `sceneid`, `transtime`), genLevelCtrl
  `commandMoveToLevel/Move/Step/Stop[WithOnOff]` (`level`, `movemode`, `rate`, `stepmode`,
  `stepsize`, `transtime`), ssIasZone `commandStatusChangeNotification` (`zonestatus`), Tuya
  datapoints, closuresWindowCovering `commandUpOpen/DownClose/Stop`, haApplianceEventsAlerts
  `commandGetAlertsRsp/AlertsNotification` (`alertscount`, `aalert` list). Commands zigbee-herdsman
  can't parse arrive as `type: "raw"` with the whole ZCL frame in `data.raw` (herdsman's
  `msg.data` buffer: `frame[2]` is the command id without manufacturer code), also a frame of
  the reserved frame types 2 and 3 and a read whose attribute list has an odd length (Livolo's
  reports); add a decoder to
  `parse_cluster_command` (crates/zigbee/src/cluster_commands.rs) when herdsman knows the command.
  Commands declared in a `custom_cluster`'s `commands` / `commands_response` are decoded like
  herdsman's (`type: "command<Name>"`, with their parameter names), using the device's custom
  clusters. Attributes the
  device writes to the coordinator (a global write) arrive as `type: "write"`, the data keyed like
  a report (`crates/devices/definitions/paulmann/500_67.rhai`).
  Attributes the device reads from the coordinator (a global read) arrive, after they are
  answered, as `type: "read"`: the attribute names are the keys of `data`, each `()` (herdsman's
  array of names: `msg.data.includes("localTime")` → `"localTime" in msg.data`).
* A toZigbee map without `key` takes every key no converter before it takes (herdsman's
  converter without `key`, `!c.key`); `key: []` takes none.
* A converter's `options` (herdsman's `options: [exposes.options.x()]`) are exposes:
  `e::simulated_brightness()`, `e::transition()`, `e::measurement_poll_interval()`,
  `e::no_occupancy_since_false()`, `e::invert_cover()`, `e::cover_position_tilt_disable_report()`, or built with
  `e::numeric(..)` etc.
* `utils.addActionGroup(payload, msg, model)` → `add_action_group(payload, msg)` (sets `action_group`
  from `msg.group_id`, the APS group the command was sent to; 0 means none).
* `msg.meta.rawData` (and `msg.meta.frameControl`, `manufacturerCode`) → `msg.frame`: the whole ZCL frame
  as a blob, header included; `()` for a message that isn't one received frame
  (`crates/devices/definitions/owon/ac221.rhai`). The frame of a `raw` message is `msg.data.raw`.
* `utils.hasAlreadyProcessedMessage(msg, model)` → `if already_processed(msg, meta) { return (); }`;
  `hasAlreadyProcessedMessage(msg, model, id)` → `already_processed(msg, meta, id)` (a sequence
  number of the payload instead of the frame's);
  `hasAlreadyProcessedMessage(msg, model, id, key)` → `already_processed(msg, meta, id, key)` (Green Power
  converters: `already_processed(msg, meta, msg.data.frameCounter, `${meta.device.ieee_address}_${id}`)`,
  then `if id >= 0xe0 { return (); }`; `crates/devices/definitions/enocean/ptm_215z.rhai`). `logger.error(text, NS)` → `log_error(text)`. `data` keys are herdsman's
  attribute names, or the numeric id as a string for unknown attributes (`"65281"`).
* `meta`: `#{ model, options (device options incl. calibration / precision), state (cached state), message, endpoint_name, is_group (a group's `/set`, herdsman's `Array.isArray(meta.mapped)`), endpoints (name -> id), multi_endpoint, multi_endpoint_skip, device: #{ ieee_address, network_address, model_id, manufacturer_name, sw_build_id, .. } }` (the fields of an exposes function's `device`).
* `globalStore.getValue(entity, key, fallback)` / `putValue(entity, key, value)` /
  `clearValue(entity, key)` → `store_get(entity, key)` (`()` when missing) or
  `store_get(entity, key, fallback)`, `store_put(entity, key, value)`, `store_clear(entity, key)`.
  The entity is the device as herdsman's `getEntityKey` makes it: `meta`, `meta.device` or the
  IEEE address as a string are one entry, cleared when the device leaves; any other string
  (`"salusIt600"`) is a scope of its own, kept until the program stops. Usable in every
  closure: converters, `convert_set` / `convert_get`, responders, `on_event`.
* `utils.postfixWithEndpointName(value, msg, model, meta)` → `postfix_with_endpoint_name(value, msg, meta)`.
* `utils.toNumber(value, property)` → `to_number(value, property)` (`parseFloat`, throwing herdsman's
  `'property' is not a number, got ..` otherwise); `utils.toNumber(value)` → `to_number(value)`.
* `utils.assertString(value, property)` / `utils.assertNumber(value, property)` →
  `assert_string(value, property)` / `assert_number(value, property)` (herdsman's error);
  `utils.assertArray(value, property)` → `assert_array(value, property)`.
* `list.join(separator)` → `join(list, separator)`; `Math.fround(v)` → `math_fround(v)`.
* `getTimeClusterAttributes()` (`lib/utils.ts`) → `time_cluster_attributes()`: the map of the genTime
  attributes (`time`, `timeStatus`, `timeZone`, `dstStart`, ...) of the moment it is called, so call it
  inside `zcl::computed` (`crates/devices/definitions/danfoss/base/local.rhai`).
* `Date.now()` → `date_now()` (milliseconds since 1970), `new Date().getTimezoneOffset()` →
  `timezone_offset()` (minutes, UTC minus local time), read when the closure runs: herdsman's
  local seconds since 2000 are `math_round((date_now() - 946684800000) / 1000.0 -
  timezone_offset() * 60)` (`crates/devices/definitions/salus_controls/base/it600.rhai`). For a
  time written to an attribute prefer `zcl::write_local_time`, which takes it when the write is
  sent. `new Date(ms).toISOString()` → `date_iso(ms)` (`2026-12-15T08:30:00.000Z`; NaN or a
  time beyond JavaScript's range throws `Invalid time value`), `new Date().toISOString()` →
  `date_iso()`. `utils.toLocalISOString(new Date(ms))` → `date_local_iso(ms)`
  (`2026-12-15T09:30:00+01:00`, the local zone), `date_local_iso()` for now; a time in a named zone
  (`new Date(ms).toLocaleString("fr-FR", {timeZone: "Europe/Paris"})` and the like) →
  `date_local_iso(ms, "Europe/Paris")` (an IANA name, daylight saving included; an unknown name
  throws `Invalid time zone specified: <zone>`), the fields then picked from the text
  (`crates/devices/definitions/gammatroniques/ticmeter.rhai`). A time kept for later (`globalStore.putValue(ep, "start", Date.now())`) is
  `store_put(meta, "start_" + msg.endpoint, date_now())`; a herdsman timer that only counts
  or forgets something is a stored time compared with `date_now()` on the next message
  (`crates/devices/definitions/echostar/sage206612.rhai`).
  `utils.assertObject(value, property)` → `assert_object(value, property)`,
  `utils.assertObject(value)` → `assert_object(value)`.
* Script functions get copies of their arguments: a helper that adds fields to a payload
  returns them (`payload += release(msg, meta)`), it can't change the caller's map.
* `typeof v === "number"` (also `utils.isNumber(v)`) → `is_number(v)` (an integer or a float).
* `Number.isInteger(v)` → `is_integer(v)` (an integer, or a finite float without a fraction).
* A local converter that wraps a native one (`fz.humidity.convert(model, msg, publish, options,
  meta)`, `legacy.toZigbee.tuya_cover_control.convertSet(entity, key, value, meta)`) calls it as a
  method: `fz::humidity().convert(msg, meta)` (a payload or `()`),
  `tz::x().convert_set(key, value, meta)` (`#{ actions, state }`, return it or add to it) and
  `tz::x().convert_get(key, meta)` (actions); an extend of one `toZigbee` converter is called
  the same way: herdsman's `{...tuya.tz.datapoints, convertSet: (..) => { ..; return
  tuya.tz.datapoints.convertSet(entity, key, value, meta) }}` is
  `without_to_zigbee(table())` in `extend` and a `to_zigbee` entry (keys: the table's) calling
  `table().convert_set(key, value, meta)`, with `fn table() { tuya::datapoints([..]) }`
  (`crates/devices/definitions/sygonix/sy_6872860.rhai`). A changed `meta.message` reaches the native `convert_set` (herdsman's
  `convertSet(entity, key, value, {...meta, message})`: `let m = meta; m.message.on_time = 5;`,
  `crates/devices/definitions/librasoft/visspoint_io4.rhai`). A native extend of one converter and its
  responders (`fz::occupancy_with_timeout()`) is called the same way, and a script responder gets
  its timers with `fz::occupancy_with_timeout().respond(msg, meta)` (actions). herdsman's
  `{...msg, type: "attributeReport", data: {occupancy: 1}}` is
  `#{ type: "attributeReport", data: #{ occupancy: 1 } }` (`crates/devices/definitions/terncy/base/local.rhai`). Changes the script made to `msg.data` reach the native
  converter (`msg.data.measuredValue *= 10` in `crates/devices/definitions/tuya/ts0201.rhai`). Only inside a
  converter of the same direction, and only on native converters. Write the call out by name
  (`.convert(`, `convert_set(`): the loader looks for it in the script's and base modules' text to
  give the converter its context, and a call through `Fn("convert")` isn't found.
* `libColor.Color.fromConverterArg(value)` as HSV (RGB through `gammaCorrected().toXY().toHSV()`) →
  `color_to_hsv(value)`: `#{ hue, saturation, value }`, `()` for a part the value leaves out.
  `c.isRGB() ? c.rgb.toHSV() : c.isXY() ? c.xy.toHSV() : c.hsv` (RGB without gamma) →
  `color_hsv(value)`, the same map.
* `utils.mapNumberRange(value, 0, 254, 0, 100)` → `map_number_range(value, 0, 254, 0, 100)`.
* `utils.getFromLookup(value, {..}, fallback)` → `get_from_lookup(value, lookup, fallback)` (a value
  that is no string or number still throws).
* `utils.getFromLookup(value, {..})` → `get_from_lookup(value, #{ off: 0, on: 1 })` (the key as
  given, lower or upper case; else herdsman's `Key 'x' not found in: [..]`). A Rhai map lists its
  keys sorted in that error: when herdsman's string keys aren't in alphabetical order, pass
  `[["on", 1], ["off", 0]]` instead. A plain `lookup[value]` (undefined when missing) is a
  `switch` without `_` arm, which gives `()`.
* `value ? "ON" : "OFF"` → `on_off(value)` (JavaScript truthiness: `0`, `""`, `()` are OFF); `!!v`
  (any truthiness test) → `js_truthy(v)`.
* `utils.toSnakeCase("ScreenWake")` → `to_snake_case(text)`; `v.toFixed(n)` → `to_fixed(v, n)` (a string, rounded like JavaScript); `JSON.stringify(v)` →
  `json_stringify(v)` (a Rhai map's keys come out sorted); `logger.warning(text, NS)` →
  `log_warning(text)`, `logger.info` / `logger.debug` → `log_info(text)` / `log_debug(text)`.
* `msg.endpoint.getClusterAttributeValue(cluster, attribute)` →
  `cluster_attribute_value(msg, cluster, attribute)` (`()` when not cached); in a `/set`
  converter `entity.getClusterAttributeValue(..)` → `cluster_attribute_value(meta, ..)` (the
  request's endpoint), anywhere (an `on_event` closure) `device.getEndpoint(1).getClusterAttributeValue(..)`
  → `cluster_attribute_value(1, ..)`. Inside a `zcl::computed` closure (a configure step that
  depends on what an earlier step read) `cluster_attribute_value(meta.device.get_endpoint(1), ..)`,
  as in an exposes function; not inside `read_then` closures: read it in the converter and
  capture the value; `device.dateCode` →
  `meta.device.date_code`.
* JavaScript's `Number(v)` → `js_number(v)` (NaN when not a number; `utils.toNumber` is `to_number`,
  which throws), `Number.parseInt(v, 10)` / `parseInt(v)` → `js_parse_int(v)` (`parseInt(v, 16)` →
  `js_parse_int(v, 16)`; `Number(v).toString(16)` → `js_string(v, 16)`), `Number.parseFloat(v)` →
  `js_parse_float(v)` (NaN when `v`
  doesn't start with an integer; Rhai's `parse_int` throws), `Math.round(v)` → `math_round(v)` (halves towards +infinity, for ints too),
  `JSON.parse(s)` → `parse_json(s)` (throws on invalid JSON), `String(v)` / `${v}` of a number →
  `js_string(v)` (`8`, not `8.0`); `String(v).padStart(2, "0")` → `js_string(v).pad_start(2, "0")`, `v.toString(16).padStart(4, "0")` → `js_string(v, 16).pad_start(4, "0")` (lengths in UTF-16 units, `" "` without a fill; not ``if v < 10 { `0${v}` }``, which gives "0-5" for -5). `${v}` of a value that may be missing → `js_text(v)`
  ("undefined" for `()`, where `js_string` writes "null" and a Rhai template ""). A bit operand
  (`v & 0xff`, `v >> 8`, `v | 0`) of a value that may be NaN, a string or missing → `js_int(v)`
  (ToInt32: NaN and `()` are 0, wrapping at 32 bits). `Math.max(...values)` →
  `math_max(values)` (NaN when one is no number, -Infinity for none), `Math.min(...values)` →
  `math_min(values)` (Infinity for none).
  A NaN stays NaN through these, but Rhai's float `==` holds `NaN == 0` true (it compares
  with a relative epsilon): test `v.is_nan()` before comparing a value that may be NaN with 0.
* Node `Buffer` on byte arrays (raw datapoints, octet strings), as methods named after Node's:
  * `data.readUInt16BE(o)` → `data.read_uint16_be(o)`; also `uint8`, `int8`, `[u]int16_be/le`,
    `[u]int32_be/le`, `read_uint_be/le(o, byte_length)`, `read_int_be/le(o, byte_length)`,
    `read_float_be/le(o)`, `read_double_be/le(o)`. Past the end they throw Node's `RangeError`.
  * `Buffer.alloc(n)` → `buffer::alloc(n)`, `Buffer.from([..])` → `buffer::from([..])` (each value
    modulo 256); `buf.writeUInt16BE(v, o)` → `buf.write_uint16_be(v, o)` and the same names as the
    reads, range checked with Node's error, fractions dropped. Call writes as methods on a
    variable: `buffer::write_uint8(buf, ..)` would change a copy.
  * `Buffer.from(s, "base64")` → `buffer::from_base64(s)`, `buf.toString("base64")` → `buf.to_base64()`.
  * `Buffer.from(s, "hex")` → `buffer::from_hex(s)` (pairs up to the first that is not hex), `buf.toString("hex")` →
    `buf.to_hex()`, `Buffer.from(s, "utf-8")` → `buffer::from_utf8(s)`. `Buffer.from(s, "latin1")` → `buffer::from_latin1(s)` (the low byte of each
    character), `buf.toString("latin1")` → `buf.to_latin1()`, `buf.toString("utf8")` →
    `buf.to_utf8()` (an invalid sequence as U+FFFD); `buf.subarray(a, a + n)` → `buf.extract(a, n)`.
    `iconv.encode(s, "GB2312")` (iconv-lite) → `buffer::from_gb2312(s)` (GBK bytes, `?` for a character it lacks).
  * `v[1] | (v[0] << 8)` on a raw array → `v.byte(1) | (v.byte(0) << 8)`: `byte(i)` is 0 past the
    end (or when `v` isn't an array), as JavaScript's `undefined` in bit operations, where
    `v[i]` would throw.
  * `v[i]` that may be past the end (JavaScript's `undefined`) → `v.get(i)` (Rhai's, `()` there).
* `node:crypto` (`crates/devices/definitions/intelbras/ifr_7001.rhai`):
  `createCipheriv("aes-128-ecb", key, null)` + `update` + `final` →
  `crypto::aes_128_ecb_encrypt(key, data)` (PKCS#7 padding, as Node's default),
  `createDecipheriv(..)` → `crypto::aes_128_ecb_decrypt(key, data)`, which throws Node's errors
  (`Invalid key length`, `error:1C80006B:Provider routines::wrong final block length`,
  `error:1C800064:Provider routines::bad decrypt`); `randomBytes(n)` → `crypto::random_bytes(n)`,
  `randomInt(max)` → `crypto::random_int(max)`. Keys and data are byte arrays. In the steps
  fixtures both sides draw the same counting bytes instead of random ones (`steps.js` stubs
  `node:crypto`, the replay calls `seed_random()`), so frames built from them compare.
* Regular expressions: `/re/flags.test(v)` → ``regex_test(`re`, v, flags)`` (`v` as `String(v)`),
  `text.match(/re/flags)` → ``regex_match(`re`, text, flags)``: `()` without a match, else the
  match and its groups (`()` for a group that took no part), with `"g"` every match. Write the
  pattern as a back-tick string, which keeps its backslashes (`` `^(\d{1,2}):(\d{2})$` ``);
  copy herdsman's regex as it is rather than checking characters by hand. Flags: `g`
  (`regex_match` only), `i`, `m`, `s`. `\d`, `\w` and `\b` are ASCII only, as in JavaScript;
  lookaround and backreferences aren't supported (the call fails as an invalid pattern).
* Return a map (merged into the state) or `()` for nothing. Calibration / precision is applied
  afterwards (`postProcessConvertedFromZigbeeMessage`), so don't round in the converter unless
  herdsman does.
* Several converters for the same cluster/type all run, in order, like herdsman.

Script toZigbee: `convertSet: async (entity, key, value, meta) => { await entity.write(...); return {state} }`
becomes

```rhai
#{ key: ["auto_off"],
   convert_set: |key, value, meta| #{ actions: [zcl::write(...)], state: #{ auto_off: value } },
   convert_get: |key, meta| [zcl::read("manuSpecificLumi", [0x0202], #{ manufacturer_code: lumi::MANUFACTURER_CODE })] }
```

* `utils.getFromLookupByValue(value, {..})` → `get_from_lookup_by_value(value, [["OFF", 0], ["ON", 1]])`
  (herdsman's `Expected one of: .., got: '..'` for another value; a third argument is the
  default), `utils.validateValue(value, [..])` → `validate_value(value, [..])`.
* `utils.getKey(lookup, value, fallback, Number)` (and `Object.keys(o).find((k) => o[k] ===
  value)`, `Object.entries(o).find(([, v]) => v === value)?.[0]`) → `get_key(lookup, value)`,
  `get_key(lookup, value, fallback)`, `get_key(lookup, value, fallback, "number")`: the first key
  whose value is `===` `value` (integer keys ascending, as JavaScript iterates an object), else
  the fallback (`()` without one); `"number"` converts the key found, not the fallback. The
  lookup is a map or `[[key, value], ..]`; the endpoint name of `msg.endpoint` is
  `get_key(meta.endpoints, msg.endpoint)`.
* In an exposes function `device.getEndpoint(1).getClusterAttributeValue(cluster, attribute)` →
  `cluster_attribute_value(device.get_endpoint(1), cluster, attribute)`, and `device.meta` is the
  device's meta. A responder that changes what they depend on returns `zcl::exposes_changed()`
  (`crates/devices/definitions/bosch/base/bmct.rhai`). A failing exposes function is only logged and
  exposes nothing, and `rhaiport compare` has no cached attributes: test it on a device that has
  them (`bosch::exposes_follow_the_cached_attributes`).
* `convert_set` may return a map `#{ actions, state }`, an action array, or a single action.
  Actions run in order after the converter returns, so a converter can't await a response; a
  check of a read result (`if ((await entity.read(...)).x !== 1) throw`) is
  `zcl::expect_read(zcl::read(...), "x", 1, "error message")`, which fails the remaining actions.
* A converter that decides from what it read (`const values = await entity.read(...); if (..)
  ..; return {state}`) returns `zcl::read_then(zcl::read(...), |values, meta| #{ actions, state })`:
  the closure runs after the read with the values (attribute name → value) and returns like
  `convert_set`; its state is published as the converter's. Options (third argument):
  `on_failure: "continue"` runs it without values when the read fails (`try { await read } catch
  {}`; default `"fail"`, the error fails the `/set`; the closure then gets the error's text as
  `meta.error`, `catch (e) {.. e.message ..}`), `group: "member"` reads the group's member
  device (`utils.getEntityOrFirstGroupMember`; default `"multicast"`: the group gets the read
  and the closure no values). Use it only where herdsman awaits a read; a read whose result
  nothing in the converter uses stays a plain `zcl::read`.
* `meta.state` / `meta.options` / `meta.message` (the whole `/set` payload, endpoint names
  stripped) / `meta.endpoint_name` as above.
* A key handled by a converter with several keys runs once per message, like zigbee2mqtt.

Reuse logic with plain functions, and build converter maps in functions when several keys share
a shape (`lumi_bool_setting` in `crates/devices/definitions/aqara/sp_euc01.rhai`). Closures may call script
functions.

A converter that also has to send something (herdsman's `await msg.endpoint.read(..)` inside a
`convert`) is `extend(#{ from_zigbee: [..], responders: [..] })`; an extend of converters and
responders only may stand in `from_zigbee`, where its converters keep their position
(`local::fz_yayrd256_alarm()` in `crates/devices/definitions/yale/base/local.rhai`).

### Shared code of a vendor (base modules)

Code several scripts of one vendor share (herdsman's `fzLocal` / `tzLocal` used by several
definitions, datapoint tables) goes into `crates/devices/definitions/<vendor>/base/<name>.rhai`, which the vendor's
scripts import:

```rhai
// crates/devices/definitions/tuya/base/local.rhai: functions only, no device(..)
const DIV = 10;
fn humidity10() {
    #{ cluster: "msRelativeHumidity", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| #{ humidity: msg.data.measuredValue / global::DIV } }
}

// crates/devices/definitions/tuya/<device>.rhai
import "local";                       // = import "local" as local;
device(#{ .., from_zigbee: [local::humidity10()] });
```

* Import by bare name. Only the script's own vendor is searched: `crates/devices/definitions/<vendor>/base/` (an
  external script: its own directory's `<vendor>/base/` first, then the bundled one). Paths and
  other vendors' modules are rejected. `import "x" as y;` gives another name.
* Use the module's names as `local::f()`, `local::CONSTANT` (with `export const`). A base module
  may import other base modules of its vendor.
* Inside a base module (as in any Rhai function) a top-level constant is `global::NAME`; a plain
  `NAME` is "Variable not found".
* Closures a base module returns (converters) work like the script's own. A script function
  also finds a base function without `local::`, but write the prefix.
* Base modules are not definitions (`device(..)` there is an error). Prefer Rhai base modules to
  native Rust for converters shared within one vendor; native Rust is for code several vendors
  share or that needs Rust (light color math, timers).

## 6. ZCL actions

`zcl::wait(ms)`: `await utils.sleep(ms)`, a pause the next action waits for (the `/set` answers
after it; a float is taken in whole milliseconds). `zcl::delayed(ms, action)`: `setTimeout(() => action, ms)`, sent later and not waited
for (its failure is only logged). `zcl::fail(message)`: `throw new Error(message)` after the actions
before it ran (a `/set` that publishes, waits, then fails: SS-Z2N's threshold checks).

`zcl::write_local_time(cluster, attribute, type, options)`: `zcl::write` of the local time in
seconds since 2000 when the write is sent (`Math.round(Date.now() / 1000 -
getTimezoneOffset() * 60 - 946684800)`, Sinopé's `currentTimeToDisplay`); `epoch: 1970` in the
options counts from 1970. The data type `"utc"` is herdsman's `UTC`.

| herdsman | Rhai |
|---|---|
| `reporting.bind(ep, coordinatorEndpoint, ["genOnOff", "seMetering"])` | `zcl::bind("genOnOff"), zcl::bind("seMetering")`. On a specific endpoint: `zcl::bind("genOnOff", #{ endpoint: 2 })`. To another endpoint than the coordinator's 1 (`ep.bind(cluster, coordinator.getEndpoint(11))`): `#{ endpoint: 11, target: meta.coordinator, target_endpoint: 11 }` (in `zcl::computed`; fails when the coordinator has no such endpoint). To a group (`ep.bind(cluster, 1)`: herdsman takes a number as a group ID): `#{ target_group: 1 }`, the group created when missing |
| `ep.addBinding("genOnOff", device.getEndpoint(3))` (a factory default recorded in the database) | `zcl::record_binding("genOnOff", #{ endpoint: 21, target: meta.device.ieee_address, target_endpoint: 3 })` (nothing is sent) |
| `for (const id of [2, 3]) { const ep = device.getEndpoint(id); if (ep) { await ep.bind(...); ... } }` | `zcl::for_endpoints([2, 3], [zcl::bind("genOnOff"), zcl::read(...)])` (actions without an endpoint run on each endpoint the device has) |
| `for (const ep of device.endpoints) { if (ep.supportsInputCluster("genBasic")) { try { await ep.read(..) } catch {} break; } }` | `zcl::on_first_endpoint_with("genBasic", [zcl::optional(zcl::read(..))])` (the actions without an endpoint run on the first endpoint with the input cluster; nothing when there is none) |
| `reporting.onOff(ep)`, `reporting.batteryVoltage(ep, {max: repInterval.HOUR, change: null})` (the helpers of `lib/reporting.ts`) | `reporting::on_off(#{ endpoint: 1 })`, `reporting::battery_voltage(#{ endpoint: 1, max: 3600, change: () })`: the helper's name in snake case (`thermostatPIHeatingDemand` → `thermostat_pi_heating_demand`), with herdsman's values (`crates/devices/src/reporting.rs`); `min`, `max` and `change` replace them as herdsman's overrides do (`change: ()` is `null`); without `endpoint`, the device's first. It returns the helper's requests as an array, which a `configure` list takes like one action: `zcl::report` and, for `batteryPercentageRemaining` / `batteryVoltage` / `batteryAlarmState`, the `zcl::read` of the attribute after it. `try { await reporting.x(ep) } catch {}` is `zcl::optional(reporting::x(..))` (the read is skipped when the configure fails) |
| `reporting.readEletricalMeasurementMultiplierDivisors(ep, true)`, `reporting.readMeteringMultiplierDivisor(ep)` | `reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1, frequency: true })` (herdsman's two or three reads), `reporting::read_metering_multiplier_divisor(#{ endpoint: 1 })` |
| `ep.configureReporting("genOnOff", [{attribute: "onOff", minimumReportInterval: 0, maximumReportInterval: 3600, reportableChange: 0}])` | `zcl::report("genOnOff", "onOff", 0, 3600, 0)`. An attribute `{ID: 0x0000, type: Zcl.DataType.UINT16}` is `#{ id: 0, type: "uint16" }`: sent with that type instead of the cluster's |
| `ep.configureReporting(cluster, [{..}, {..}], {manufacturerCode: Zcl.ManufacturerCode.X})` (several records, options) | `zcl::report(cluster, [#{ attribute: "a", min: 0, max: 3600, change: 1 }, #{ attribute: "b", .. }], #{ manufacturer_code: 0x1337, endpoint: 1 })`: one frame with every record, as herdsman sends it (not one `zcl::report` per record). The options are those of `zcl::read` without the response flags; the manufacturer code is also accepted by the single form. A manufacturer specific attribute's own code wins over the one given, and records that end up with different codes fail like herdsman's `Cannot have attributes with different manufacturerCode` (`crates/devices/definitions/datek/0402946.rhai`) |
| `ep.write(cluster, {...}, {profileId: 0xC001})` | add `profile: 0xc001` to the options of `zcl::read/write/command` (Z-Stack then sends from the endpoint registered with that profile) |
| `ep.command(cluster, cmd, payload, {manufacturerCode: null})` | add `manufacturer_code: ()` to the options of `zcl::read/write/command`: sent without a manufacturer code, not even the custom cluster's |
| `ep.write(cluster, {...}, {srcEndpoint: 110})` | add `src_endpoint: 110` to the options of `zcl::read/write/command` (the coordinator endpoint it is sent from) |
| `ep.read(cluster, [...], {sendPolicy: "queue"})`, `{disableRecovery: true}`, `{timeout: 3000}` | add `send_policy: "queue"` (herdsman's names: `immediate`, `bulk`, `queue`, `keep-payload`, `keep-command`, `keep-cmd-undiv`), `disable_recovery: true` or `timeout: 3000` (milliseconds the response is waited for, instead of 10 s) to the options of `zcl::read/write/command`. Port them wherever herdsman passes them, `bosch.manufacturerOptions` (which carries `sendPolicy: "immediate"`) included. Without one the request gets herdsman's default for its command |
| options of any `zcl::` function | snake_case keys only, each function accepts the ones it reads: `endpoint` (all); `manufacturer_code` (`()` for herdsman's `null`), `profile`, `send_policy`, `disable_recovery`, `src_endpoint`, `timeout` (requests: `read`, `write`, `command`, `command_response`, `send_report`); `disable_response`, `disable_default_response` (`read`, `write`, `command`, `send_report`; `disable_default_response` also of `report`; a read with `disable_response` is only sent and reads nothing); `tsn` (`command_response`: the answered command's); `direction` (`send_report`). Herdsman's frame options of `write`, `command`, `write_structured` and `read_response`: `tsn` (`{transactionSequenceNumber}`), `reserved_bits` (`{reservedBits}`, 0 to 7), `direction: "server_to_client"` / `"client_to_server"` (`{direction: 1}` / `0`) and `write_undiv: true` (`{writeUndiv: true}`, a Write Attributes Undivided, not waited for; accepted and ignored by `write_structured` / `read_response`, as herdsman does; `crates/devices/definitions/livolo/base/local.rhai`). Any other key (herdsman's `manufacturerCode`) or a value of the wrong type is an error |
| `ep.write(cluster, {1: {value: Buffer.from([1, 0, ..]), type: 1}})` (a data type herdsman doesn't define), `{4865: {value: [..]}}` (no type: herdsman's `undefined`) | `zcl::write(cluster, [[1, 1, [1, 0, ..]], [4865, (), [..]]])`: a data type is a name or any number, `()` herdsman's `undefined` (written as type 0); for a type herdsman doesn't define and for `undefined` the value is a byte list written as it is (herdsman's `BuffaloZcl.write` default), anything else fails with `Write for '<type>' not available` |
| `ep.readResponse(cluster, tsn, {8194: {value: 0n, type: 0x0e}}, opts)` | `zcl::read_response(cluster, tsn, [[8194, 0x0e, 0]], opts)`: a Read Attributes Response (every attribute a success), sent server to client and not waited for, with the manufacturer code given, else the cluster's; the attributes as `zcl::write`'s |
| `ep.read("genBasic", ["modelId"], {manufacturerCode})` | `zcl::read("genBasic", ["modelId"], #{ manufacturer_code: 0x115f, endpoint: 1 })` |
| `ep.write("manuSpecificLumi", {0x0201: {value: 1, type: 0x10}}, {manufacturerCode, disableResponse})` | `zcl::write("manuSpecificLumi", 0x0201, "bool", 1, #{ manufacturer_code: lumi::MANUFACTURER_CODE, disable_response: true })`. The data type is required: look it up in herdsman's cluster definition (zigbee-herdsman `src/zspec/zcl/definition/cluster.ts`) |
| `ep.report(cluster, {measuredValue: 2150}, {direction: Zcl.Direction.SERVER_TO_CLIENT, srcEndpoint: 1, disableResponse: true})` (the coordinator acting as a bound sensor) | `zcl::send_report("msTemperatureMeasurement", [["measuredValue", 2150]], #{ direction: "server_to_client", src_endpoint: 1, disable_response: true })`: a Report Attributes command, the attributes as `zcl::write`'s list (`[name, type, value]` for another type); `zcl::report` is `configureReporting` (`crates/devices/definitions/shelly/sbtr_001aeu.rhai`) |
| `ep.write(cluster, {a: 1, b: {value: 2, type: 0x21}})` (several attributes in one write) | `zcl::write(cluster, [["a", 1], ["b", "uint16", 2]], opts)`: in herdsman's order, an entry without a type takes the cluster's |
| `ep.writeStructured(cluster, [{attrId, selector: {indexes: [0], indicatorType}, dataType, elementData}], opts)` | `zcl::write_structured(cluster, [#{ attribute: "inputActions", selector: #{ indexes: [0], indicator: "add" }, type: "array", value: .. }], opts)`: Write Attributes Structured (0x0f), waited for; like herdsman, the statuses of the response aren't checked. `indicator` is `whole` (the default), `add` or `remove`; without `selector` the whole attribute is written, `selector: ()` (herdsman's `null`) writes no selector; `type` a name or an ID, left out for herdsman's `undefined` (the value's bytes as they are; Livolo's cover); `disable_response: true` isn't waited for (`crates/devices/definitions/ubisys/base/local.rhai`) |
| `ep.write(..)` / `ep.command(..)` with `{disableResponse}` / `{disableDefaultResponse}` | `disable_response: true` / `disable_default_response: true`. Keep herdsman's name: `disableResponse` doesn't wait for the response (a write is still a Write, never a Write No Response); `disableDefaultResponse: true` changes nothing in a read or write (herdsman's default for them) and makes a command not waited for; `false` in a read, write or configure reporting (`disable_default_response: false`, also of `zcl::report`, `zcl::write_local_time` and the modern extends; herdsman's `reporting.*` with `{disableDefaultResponse: false}`) asks the device for a default response |
| `ep.command("genLevelCtrl", "moveToLevel", {level, transtime}, opts)` | `zcl::command("genLevelCtrl", "moveToLevel", #{ level: 254, transtime: 0 }, #{ manufacturer_code, disable_response })`: any command of herdsman's cluster table by name, the parameters encoded like herdsman (missing parameter / out of range errors as herdsman words them). Clusters the table doesn't know: `zcl::command(cluster, 0x42, [payload bytes], opts)` |
| `ep.commandResponse(cluster, command, payload, {}, msg.meta.zclTransactionSequenceNumber)` | `zcl::command_response(cluster, "syncResponse", #{ payload: bytes }, #{ endpoint: msg.endpoint, tsn: msg.tsn })`: a command of the cluster's `commandsResponse` (a custom cluster's `commands_response` included) by name or ID, with its parameters or encoded bytes, sent server to client with the cluster's manufacturer code, not waited for; without `tsn` a new transaction |
| `ep.zclCommandBroadcast(255, 0xffff, cluster, "alarmControl", {..}, opts)` | `zcl::command_broadcast(255, 0xffff, cluster, "alarmControl", #{ .. }, opts)`: to every device behind the broadcast address, not waited for (`crates/devices/definitions/bosch/bsd_2.rhai`) |
| `clearTimeout(globalStore.getValue("name", "timer"))`, a timer kept under a name for all devices | `zcl::cancel_timers_of_all(key)` (`zcl::cancel_timers(key)` only cancels the device's) |
| `device.powerSource = "Battery"; device.save()` | `zcl::set_power_source("Battery")` |
| `const i = device.endpoints.indexOf(device.getEndpoint(3)); if (i !== -1) { device.endpoints.splice(i, 1); device.save(); }` | `zcl::remove_endpoint(3)`: the endpoint leaves the device's record (`crates/devices/definitions/candeo/c_zb_rd1pv2_dim.rhai`) |
| `device.meta.openingMode = mode; device.save()` | `zcl::set_device_meta("openingMode", mode)`; read back as `meta.device.meta.openingMode` (also `device.meta` in an exposes function) |
| `meta.deviceExposesChanged()` | `zcl::exposes_changed()` (zigbee2mqtt republishes `bridge/devices` and the Home Assistant discovery) |
| `await tuya.configureMagicPacket(device, coordinatorEndpoint)` | `tuya::configure_magic_packet()`: the genBasic read, an unsupported or unreportable attribute ignored (`ignoreUnsupportedAttribute`), any other failure fails configure. Not `zcl::optional(zcl::read(..))`, which ignores every failure |
| `utils.ignoreErrors(() => ..., ["UNSUPPORTED_ATTRIBUTE"])` | `zcl::ignore_status([actions], ["UNSUPPORTED_ATTRIBUTE"])`: a response with a listed ZCL status skips the rest of the actions and isn't an error |
| `device.softwareBuildID = \`0.0.0_00${device.applicationVersion}\`; device.save()` | `zcl::computed(\|meta\| [zcl::set_sw_build_id(..)])` with `meta.device.app_version` (`crates/devices/definitions/aqara/ctp_r01.rhai`) |
| `device.modelID = "70E838TY"; device.save()` | `zcl::set_model_id("70E838TY")` (the definition is looked up again right away; zigbee2mqtt keeps its definition until it resolves the device again) |
| `if (device.powerSource === "Unknown") { device.powerSource = "Mains (single phase)"; device.save(); }` | `zcl::set_power_source_when_unknown("Mains (single phase)")` |
| `device.customReadResponse = (frame) => frame.isCluster("genTime")` (no answer to the device's reads of a cluster, also when zigbee2mqtt sets it in `onEvent` on start) | `extend: [ignore_read_requests("genTime")]`: the device's reads of that cluster get no answer; its other reads are answered as before (`crates/devices/definitions/woolley/bsd29_bsd59.rhai`) |
| `device.customReadResponse` answering the device's reads from `endpoint.getClusterAttributeValue(..)` | native, a `CachedReads` table (`schneider_electric::answer_wiser_reads()`); the values are what `zcl::save_attributes` and the device's reports put there |
| `try { await ep.read(...) } catch {}` / `.catch(...)` | `zcl::optional(zcl::read(...))` |
| `try { ...several steps } catch {}` (the first failure skips the rest) | `zcl::attempt([...])` |
| `try { ...steps } catch { ...fallback }` | `zcl::attempt([...], [fallback])`: the first failure skips the remaining steps and runs the fallback (a catch that only logs at debug level is empty; `logger.warning(`.. ${error.message}`)` is `zcl::warn(".. {error}")`, `{error}` replaced by the error caught; `logger.error(..)` is `zcl::log_error(..)`, a step like `zcl::warn`: `log_error(..)` logs at once) |
| A loop retrying steps (`while (retryCount < 3) { try { ..; break } catch (error) { retryCount++; logger.warning(..); await utils.sleep(2000 * retryCount) } }`) | `zcl::retry(3, 2000, [actions], #{ growing_pause: true, warn: "Configure attempt {attempt} failed: {error}", exhausted: "Failed to configure device after {attempts} attempts" })`: all `actions` again after the pause (n times `2000` after the n-th failure with `growing_pause`), the last failure is the result; without options a fixed pause and no logs (`crates/devices/definitions/sunricher/sr_zg9093trv.rhai`) |
| `await utils.sleep(ms)` in configure | `zcl::wait(ms)` |
| A configure step whose values are taken when it runs (`ep.write("genTime", {time: Date.now() ..})`) | `zcl::computed(\|meta\| [actions])`: the closure runs when the step is reached, with the device's `meta` and the coordinator's IEEE address as `meta.coordinator` (`coordinatorEndpoint.deviceIeeeAddress`, `crates/devices/definitions/owon/slc631.rhai`) (`crates/devices/definitions/heiman/base/air_quality.rhai`) |
| `for (const r of endpoint.configuredReportings) ..` (reportings recorded when the step runs) | inside `zcl::computed`: `meta.device.get_endpoint(1).configured_reportings`, records `#{ cluster, attribute, min, max, change }` by name (an unknown attribute by its ID) (`crates/devices/definitions/lixee/zlinky_tic.rhai`) |
| `await Promise.allSettled([..requests])` and then throwing the first rejection | `zcl::all_settled([actions])`: every action runs, then the first failure (if any) is the result |
| `await ep.readReportingConfig(cluster, [{attribute: "a"}, ..])` | `zcl::read_reporting_config(cluster, ["a", ..], #{ endpoint: 1 })`: Read Reporting Configuration; the answered configurations are recorded in the database like herdsman's |
| `if ([..].includes(device.manufacturerName) \|\| [..].includes(device.applicationVersion)) {..} else {..}` | `zcl::if_device(#{ manufacturer_name: [..], app_version: [..], sw_build_id: [..] }, [actions], [otherwise])` (any listed value matches; nest for "and") |
| `setTimeout(() => publish({...}), ms)` / timers in `globalStore` | `zcl::timer(key, ms, zcl::publish_state(#{...}))`, `zcl::cancel_timers(key)` (in responders) |
| `publish({...})` in a converter (several payloads from one message) | `zcl::publish_before(#{...})` from a responder: published right away, in order, before the converters' payload of the message, calibrated and rounded like it (`crates/devices/definitions/candeo/c_zb_sr5br.rhai`) |
| `await endpoint.unbind("genPollCtrl", coordinatorEndpoint)`, also behind `if (endpoint.binds.some((b) => b.cluster.name === "genPollCtrl"))` | `zcl::unbind_if_bound("genPollCtrl", #{ endpoint: 1 })` (skipped when the database records no binding of the cluster to the coordinator, as herdsman's `unbind`; a `NO_ENTRY` answer counts as done). To another target (`endpoint.unbind(cluster, endpoint)`): `target` / `target_endpoint` / `target_group` as in `zcl::bind`, skipped without a recorded binding to it (`crates/devices/definitions/nodon/base/local.rhai`) |
| `utils.attachOutputCluster(device, ep, "genOnOff")` | `zcl::attach_output_cluster("genOnOff", #{ endpoint: 1 })` |
| `m.setupConfigureForReporting(cluster, attribute, {config, access, endpointNames})` / `m.setupAttributes(device, ..)` in a hand-written configure | `zcl::setup_reporting(#{ cluster, attribute, config: #{ min, max, change }, access: "GET", endpoint_names })`: bind, report, read with GET (failure ignored) on the named endpoints, else every endpoint with the input cluster |
| `m.setupConfigureForReading(cluster, attributes, endpointNames, {manufacturerCode})` in a hand-written configure | `zcl::setup_reading(cluster, [attributes])` (on every endpoint with the input cluster), `zcl::setup_reading(cluster, [attributes], #{ endpoint_names, manufacturer_code })` |
| `m.setupConfigureForBinding(cluster, "input", endpointNames)` in a hand-written configure | `zcl::setup_binding(cluster)` / `zcl::setup_binding(cluster, #{ endpoint_names })`; `"output"` → `#{ cluster_type: "output" }` |
| `ep.configureReporting(...)` on a given endpoint | `zcl::report(cluster, attribute, min, max, change, #{ endpoint: 2 })` |
| ZCL array attributes (`{type: 0x48, value: {elementType, elements}}`) | write with data type `"array"` and value `#{ elementType: 0x20, elements: [...] }`; reports decode to the element array |
| `{value: Buffer / Uint8Array / [bytes], type: 0x42}` (CHAR_STR from bytes) | `"char_str"` with a byte array: written as is like herdsman, so the bytes must start with their own length |
| `utils.saveClusterAttributeKeyValue` / `ep.saveClusterAttributeKeyValue(cluster, {...})` | `zcl::save_attributes(cluster, #{ colorCapabilities: 29 })` |

Attribute names follow zigbee-herdsman. Unknown attributes can be given by numeric id.
Clusters added with `custom_cluster` can be named, and their declared commands sent by name
(`zcl::command("manuSpecificX", "press", #{ button: 1 })`): the command is looked up and
encoded with the device's custom clusters when it is sent. A command with a `response` is sent
with disable-default-response set and waits for that response, as in herdsman.

**`onEvent`** (definition or local extend key): a handler that only sends requests is
`on_device_announce: [actions]` (`deviceAnnounce`) or `on_event: [#{ events: ["start",
"deviceJoined", "deviceAnnounce", "deviceNetworkAddressChanged", "deviceInterview",
"deviceOptionsChanged"], actions: [..] }]` (`options: ["x"]` next to `events` runs a
`"deviceOptionsChanged"` hook only when one of these options has another value: herdsman's
comparison of `event.data.from` with `event.data.to`;
`"deviceInterview:successful"` for `event.data.status === "successful"`; `await
utils.sleep(ms)` → `zcl::wait(ms)`). A handler with logic is a closure, `actions: |event, meta|
[..]`: `event` is the name it fired for (one of `events`, `"deviceInterview:successful"` for a
successful interview), `meta` the device's converter context (`meta.device`, `meta.state`,
`meta.options`; for `"deviceOptionsChanged"` also `meta.event_data`, herdsman's `event.data`:
`#{ from, to }`, the options before and after the change, `crates/devices/definitions/orvibo/t40w4z.rhai`); it may use the store (`store_put`, `store_clear`) and returns the steps to send
(an action, actions or `()`). A failing step is logged and the next one runs; a throwing closure
is logged and sends nothing. For herdsman's handler that stops at its first failure, return
`[zcl::attempt(steps, [zcl::rethrow()])]` (`zcl::rethrow()` in a fallback fails with the error
caught, herdsman's `throw error` in a `catch`; `crates/devices/definitions/aurora_lighting/base/rotary.rhai`). herdsman's `stop` event needs no port: the store is not kept
across restarts.
**`meta.overrideHaDiscoveryPayload`** (definition or local extend key):
`override_ha_discovery_payload: |payload, options| { ..; payload }` changes each Home Assistant
discovery payload of the device, after the topics are filled in and before the user's
`homeassistant` options, as zigbee2mqtt calls it. `payload` is the payload as published (full key
names, `availability` a list), `options` the device's options. Rhai passes maps by value, so the
closure returns the payload (herdsman's early `return;` is `return payload;`); anything else is
logged as `Failed to override HA discovery payload` and publishes the payload unchanged.
JavaScript regular expressions have no Rhai form: write them as string tests
(`crates/devices/definitions/asteroid/base/local.rhai`: `\b<word>\b`, `(?:^|_)<word>$`). Check the result
with the ha-discovery skill's device comparison, which runs herdsman's function.
Converters that answer the device or schedule work are `responders: [#{ cluster, types,
respond: |msg, meta| [actions] }]` (definition or local extend key); they run after the
`fromZigbee` converters and return actions, not state.

## 7. Not supported from scripts (needs native Rust)

* `onEvent` handlers that use the event's data beyond its name (`event.data.device` of another
  device, `deviceExposesChanged`), and periodic work started there
  (polling: use the native extends: Tuya time sync, `poll`, SONOFF).
* Groups, scenes.
* Answering requests the device sends (weather, irrigation records).
  Responses that arrive as `raw` frames and need follow-up requests or timeouts (SONOFF
  `readRecordWithMultiConsumption`) need a native responder; see `crates/devices/src/vendors/sonoff/energy/records.rs`.
* Modern extends not in section 3 (e.g. `m.windowCovering`, `m.co2`,
  `m.actionEnumLookup`, `m.ota`-only details): look for a
  native equivalent first (`grep -rn "pub fn" crates/devices/src/converters crates/devices/src/extends crates/devices/src/vendors`). Otherwise compose it from
  `fz::`/`tz::`/script converters and `zcl::` actions so the exposes match, or add a native extend
  in Rust following `native-code.md` (generic: `crates/devices/src/extends/<feature>.rs` registered in
  a `register_*` function of `crates/devices/src/script/extend_fns/<topic>.rs`; vendor: `crates/devices/src/vendors/<brand>`
  bound in `crates/devices/src/script/modules/<brand>.rs`; with a test in `crates/devices/src/tests/`).

## 8. Rhai pitfalls

* Rhai keywords get a trailing underscore: `e::switch_()`, `e::enum_()`.
* Top-level `const`s are not visible inside functions or closures at call time (only functions
  are kept after loading). Use literals, module constants (`lumi::MANUFACTURER_CODE`,
  `sonoff::CLUSTER`) or a function returning the value.
* Integer division truncates: `5 / 2 == 2`. Use `5.0 / 2` or `v * 0.1` for herdsman's float maths.
  `precision_round(v, n)` is herdsman's `precisionRound`.
  `utils.calibrateAndPrecisionRoundOptions(v, options, "humidity")` inside a converter is
  `calibrate_and_precision_round_options(v, meta.options, "humidity")`: the calibration after
  the converter still applies, twice as in herdsman (`crates/devices/definitions/custom_devices_diy/ptvo_switch.rhai`).
* Maps: `#{ a: 1 }`, dynamic keys `m[key] = v`. A missing property is `()`; test it with
  `type_of(x) == "()"`. `p += other` merges maps.
* `&`, `|` and `<<` don't bind as in JavaScript: `flags & 0x80 != 0` is `flags & (0x80 != 0)` and
  throws. Write `(flags & 0x80) != 0`.
* A closure captures the variables it names itself, not what only a closure nested in it names, and a
  variable named like a function (`cluster`) is the function inside a closure: name it differently.
* A call to a function that doesn't exist fails only when the line runs, so `validate` and
  `rhaiport compare` pass. Run every converter once in a test or a fixture.
* At most 8 nested calls in a debug build (closures of `map` / `some` count): prefer a `for` loop to a
  closure that calls functions with closures of their own.
* `arr.index_of(x)` with a string `x` looks up a *function* of that name: write a `for` loop for
  JavaScript's `indexOf(value)`. `arr.contains(x)` compares values.
* Maps sort their keys, so a JavaScript object literal whose order matters (a lookup the exposes
  list, gestures matched in order) is an array of `[key, value]` pairs.
* `zcl::optional(action)` takes one action; wrap each of several in its own `zcl::optional`, or
  use `zcl::attempt([..], [])`.
* There is no `char()`: `buffer.to_latin1()` turns bytes into text.
* `switch` arms with no match yield `()`; a converter returning `()` publishes nothing.
* Strings: `"a,b".split(",")[0]`, `x.to_string()`, `parse_int("12")`. Arrays: `for x in arr`,
  `arr.len()`.
* `msg.data` attribute values are already decoded: numbers, strings, booleans, arrays of bytes for
  octet strings, maps for Lumi structs given as `65281`.
