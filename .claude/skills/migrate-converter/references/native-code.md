# Adding native Rust building blocks

Read this before writing any Rust for a port. Native code is for what scripts can't express
(`rhai-api.md` section 7), and only when the user agreed or asked for full support. It has to fit
the existing structure: the code base is layered, and each kind of code has one place.

## 1. Where code goes

| What | Where | Example |
|---|---|---|
| Generic herdsman `fz.*` / `tz.*` converter | `devices/src/converters/{fz,tz}.rs`, re-exported in `converters/mod.rs` | `fz_on_off`, `tz_power_on_behavior` |
| Generic modern extend (`m.*` of `modernExtend.ts`) | `devices/src/extends/<feature>.rs`, re-exported in `extends/mod.rs` | `extends/occupancy.rs`, `extends/measurement.rs` |
| Light / color logic | `devices/src/light/` | |
| Vendor logic (`lib/<vendor>.ts`, `<vendor>Extend`, `<vendor>Light`) | `devices/src/vendors/<brand>.rs` or `vendors/<brand>/` (section 2), one per brand | `vendors/gledopto.rs`, `vendors/sonoff/`, `vendors/shelly/` |
| Rhai binding of a vendor extend | `devices/src/script/modules/<brand>.rs` | `sonoff::` module |
| Rhai binding of a generic extend | the matching `register_*` function in `devices/src/script/extend_fns/<topic>.rs` (`basic`, `attributes`, `metering`, `light`, `thermostat`, `quirks`; shared argument parsing in `args.rs` and `script/convert.rs`: `endpoint_names`, `flag`, `strings`, `opt_int` for an optional integer that must be valid when given), called from `extend_fns/mod.rs` | `attributes::register_attributes` |
| A new kind of device request (`Action` variant) | `devices/src/action/mod.rs` + a handler in `crates/zigbee/src/execute/` (section 5) | `Action::Timer` |
| ZCL wire format (data types, frames, cluster table) | `crates/protocol/src/zcl/` | |
| Tests of a device | `devices/src/tests/<brand>.rs` or `tests/<brand>/<area>.rs` (section 8) | `tests/sonoff/power.rs`, `tests/tuya/lights.rs` |

Dependencies only point down: `protocol` ← `devices` ← `zigbee` (crates, so the compiler checks it). Nothing in `crates/zigbee`,
`crates/protocol` or a generic module may call into `vendors/`. If generic code needs a vendor
helper, the helper isn't vendor specific: move it down (e.g. the firmware version comparison is
`DeviceRecord::firmware_supports`, not a SONOFF function).

## 2. Vendor code layout

* A vendor starts as one file, `vendors/<brand>.rs`. Once it passes ~500 lines, or covers
  several feature areas, it becomes a directory like `vendors/shelly/` and `vendors/sonoff/`:
  * `mod.rs`: cluster name, manufacturer code, the extends every device of the brand uses, and
    `pub use` of the public API of the submodules. Callers only use this facade.
  * `helpers.rs`: helpers shared inside the vendor (cluster command / read builders, frame
    decoding), `pub(super)`.
  * one file per feature area (`switch.rs`, `sensors.rs`, `scenes.rs`), and a subdirectory for a
    large area (`energy/{overload,consumption,records}.rs`).
* Never add `vendors/<brand>_<feature>.rs` next to `vendors/<brand>.rs`: convert to the
  directory instead. Never group several brands by feature (`vendors/lights/`): each brand gets
  its own file, even a small one (`vendors/ledvance.rs`, `vendors/muller_licht.rs`).
* Name files after what they hold (`philips/light.rs`, not `philips/native.rs`): everything in
  `vendors/` is native code.
* Register the new file in `vendors/mod.rs` (or the brand's `mod.rs`) and bind it to Rhai in
  `script/modules/<brand>.rs`, grouped with small `register_*` functions per feature.

## 3. Reuse before writing

Search before adding a helper (`grep -rn "pub fn\|pub(crate) fn\|pub(super) fn" devices/src crates/protocol/src/js crates/model/src/util.rs`).
These already exist:

| Need | Use |
|---|---|
| fromZigbee converter value | `converters::{fz, num, cached}`, `REPORT`, `command_types([...])`, `MessageType` |
| toZigbee converter | `ToZigbee::new([keys]).on_set(\|key, value, set\| ..).on_get(..)`, `.get_actions(vec![read(..)])` for a fixed `entity.read(..)`, `.with_options(..)`; `with_set` / `with_get` for an existing `NativeSet` / `NativeGet`. Don't write `ToZigbee { .. }` literals or a private `converter(..)` / `set_only(..)` helper |
| Custom clusters (`m.deviceAddCustomCluster`) | `CustomCluster::new(id, name, &[(id, name, data_type)], attribute_code)`, `.manufacturer(code)` for the cluster's own `manufacturerCode`, `.with_commands(json!({..}), json!({..}))` for its `commands` / `commandsResponse` (herdsman's JSON shape, `Command::new(id, name).param(..)` to build one) |
| Actions on a cluster | `ZclAction::{read, write, command}` builders with `.endpoint(..)`, `.manufacturer(..)`, `.disable_response(..)` (herdsman `disableResponse`), `.disable_default_response(..)` (herdsman `disableDefaultResponse`: port each under its own name, a write waits for its response unless `disableResponse`); `converters::{read, write, command}` as `Action` shortcuts. Don't write `ZclAction::Read { .. }` literals |
| Cluster specific commands | `converters::cluster_command(gen_level_ctrl::MoveToLevel { .. })` with the structs generated from herdsman's cluster table (`protocol::zcl::specific`, one module per cluster); `light::light_command(..)` / `light::level_command(..)` for level / color commands with herdsman-converters' `optionalParams`, `converters::on_off_command`. `converters::command(cluster, id, bytes)` only for commands herdsman's table doesn't know (manufacturer clusters, Tuya IDs) |
| herdsman `utils.getFromLookup` / `getFromLookupByValue` / `getKey`, `lookup[value]` | `devices::utils::{get_from_lookup, get_from_lookup_by_value, get_key}` (`String`, `&str` or `i64` keys; `.ok()` where herdsman's `lookup[value]` is `undefined`), tables with `devices::utils::table`. Don't write `table.iter().find(..)` lookups |
| `m.numeric` / `m.binary` / `m.enumLookup` from Rust | `extends::{numeric, binary, enum_lookup}` with `AttributeArgs { entity_category, .., ..AttributeArgs::new(name, cluster, attribute, description, access) }` and `NumericArgs { scale: Some(Scale::Factor(10.0)), .. }` |
| `setupConfigureForReporting` / `ForReading` / `ForBinding`, `setupAttributes` | `extends::{configure_for_reporting, configure_for_reading, configure_for_binding}` (with `endpointNames`), `extends::{setup_attributes, setup_reporting}` inside a `ForEachEndpoint`; `EndpointSelector::named_or_cluster`. Don't build the endpoint selection by hand |
| herdsman `utils.assertNumber` / `assertString` / `toNumber`, `Number(v); assertNumber(v)` | `devices::utils::{assert_number, assert_string, to_number, number}` |
| Duplicate message check | `converters::msg_processed` / `meta.store.already_processed` |
| JavaScript coercion (`Number(v)`, `String(v)`, `${v}`, `typeof`, `parseFloat`, `!!v`, `===`, `x & 0xff` / `>>> 0`) | `protocol::js::{number, string, type_of, parse_float, truthy, strict_eq, to_int32, to_uint32}` |
| Payload / JSON object access (`msg.data.x`, `meta.state.x`, `result.x = ..`) | `devices::{Fields, PayloadExt}`: `get_f64` / `get_u64` / `get_str` / `get_bool` / `get_on_off`, `defined(key)` for `value.key != null`, `p.set(key, value)` |
| `"ON"` / `"OFF"` (`value.toLowerCase() === 'on'`, `state ? 'ON' : 'OFF'`) | `types::OnOff` (`s.parse()`, `OnOff::from(bool)`, `.into()` for JSON) |
| `"OPEN"` / `"CLOSE"` (`closed ? 'CLOSE' : 'OPEN'`) | `types::OpenClose` (`OpenClose::closed(bool)`, `.into()` for JSON) |
| `if (Array.isArray(meta.mapped)) throw new Error("Not supported for groups")` | `set.not_for_groups()?` |
| `device.powerSource = ..`, `device.meta.x = ..`, `device.softwareBuildID = ..; device.save()` | `Action::set_device_field(DeviceField::PowerSource, value)` (`SwBuildId`, `HwVersion`, `Meta(key)`, `CheckinInterval`) |
| Lumi `manuSpecificLumi` reads / writes with `manufacturerOptions.lumi` | `vendors::lumi::helpers::{lumi, lumi_write, lumi_write_to, lumi_read}` |
| herdsman `utils.toCamelCase` | `devices::utils::to_camel_case` |
| `/set` / `/get` converter context (`meta.message`, `meta.endpoint_name`, `entity`, `meta.mapped.meta.*` flags) | `SetMeta` (`set.message`, `set.endpoint_name`, `set.target`, `set.definition_flag(..)`: herdsman `getMetaValue(.., "allEqual")`, so groups need every member to agree) |
| herdsman-converters `libColor.syncColorState` / color mode state (`color`, `color_mode`, `color_temp`) | `light::ColorState` (`of`, `xy`, `hs`, `color_temp`, `.synced(state, range, options)`) |
| A converter wrapping another one (`fz.x` / `tz.x` plus a quirk) | call the inner converter's named function (fromZigbee: `converters::{electrical_measurement, on_off}`, `extends::cover_position_tilt`; `/set`: `extends::cover_position_set`, `light::{color_set, effect_set, onoff_brightness_set}`; make it `pub(crate)` if needed). Keep the metadata with `fz_x().with_convert(|msg, meta| ..)`, or build `tz_x()` and replace its `set`. Don't take the `FzImpl::Native` / `SetImpl::Native` closure out of a built converter with `let .. else { unreachable!() }` |
| Rounding / publishing numbers | `devices::number::{precision_round, js_precision_round, number_json}` |
| Time | `util::{now_ms, local_utc_offset_secs}` |
| Reading bytes | `protocol::zcl::Reader` (`u8`, `u16`, `u32`, `uint_n`, `int_n`) |
| The ZCL frame of a message | `ZclMessage::frame()` (also for `MessageType::Raw`) |
| Firmware gates | `DeviceRecord::firmware_supports`, `Action::IfFirmware` |
| State between messages | `meta.store` (section 4) |
| Tuya datapoint tables (`meta.tuyaDatapoints`) | `vendors::tuya::datapoints`; a missing `tuya.valueConverter` becomes a `ValueConverter` variant (`vendors/tuya/value_converters.rs`, structured payloads in `decoders.rs`) |
| Script converters that schedule work | script `responders` (`RespondImpl::Script`) with `Action::Timer` |
| Tuya switch / plug features (`tuyaOnOff`) | `vendors::tuya::on_off` (`vendors/tuya/switch/`); manufacturer predicates are `Feature::If` / `Unless` |
| Device predicates in configure / polls | `Action::IfDevice` with a `DeviceCondition` |
| A converter calling `publish(..)` before returning (`lumi_action` release) | responder returning `Action::PublishBefore` (published before the converters' payload; converters run first, so they leave what to publish in `meta.store`) |
| A converter that needs a responder (timers) | return an `Extend` with both; scripts put it in `from_zigbee:` at herdsman's position (`lumi::occupancy()`) |
| Lumi attributes (`numericAttributes2Payload`) and Lumi converters / extends | `vendors::lumi` (`vendors/lumi/`), script bindings in `script/modules/lumi.rs` and `lumi_extends/` |

Never re-implement these inline, not even as a `match` on a few values: herdsman's coercion
rules and error messages (`Key 'x' not found in: [..]`, `'key' is not a number, got ..`) reach
users as `/set` errors, and hand-written copies drift (earlier ports printed JSON-quoted values,
matched only one letter case, or invented messages). A missing herdsman `lib/utils.ts` helper
goes into `devices/utils.rs`, a missing JavaScript rule into `src/js.rs`, each with a test pinning
herdsman's behaviour.

If what you need exists privately in another module, make it shared (move it to the closest
common parent, or to `model::util` / `devices/number.rs`) instead of copying it. A vendor's own
cluster helpers belong in its `helpers.rs`, not in every file that uses them.

## 4. State and time

* State a converter keeps between messages lives in the per device store:
  `meta.store.with(meta.device.ieee_addr, "<key>", |v: &mut T| ...)` (herdsman `globalStore`;
  `ieee_addr` is a `types::Ieee`, which is `Copy`).
  It is cleared when the device leaves or is removed. Never use a `static`, and never add
  per-device fields to `Zigbee` or `App`.
* Delayed or repeated work is an `Action::Timer { key, ms, action }` / `Action::CancelTimers`
  returned by the converter. Converters never `tokio::spawn`.
* Work that needs the device record or the store at the time it runs (a timer step that reads
  state another message changed) is `Action::for_device(|dev, store, state| -> Vec<Action>)` (a
  `ReadThen` without a read), which can return a `Timer` with itself again (see
  `BrightnessMove::step` in `devices/action/device.rs`); `ReadThen::with_cx(None, |cx| ..)` when
  it needs the whole `ContinuationCx` (the group, the coordinator's address). The logic stays in
  `devices/`; never add an `Action` variant whose executor contains converter logic.
* If something per device really must live in the core or the application, clear it in
  `App::forget` (through its aggregate's `forget`).

## 5. Actions

Compose the existing variants first: `Zcl`, `SetDeviceField`, `EnsureIasEnrollment`, `Restore`,
`ReadThen` (a read, then a continuation `(values, &Meta) -> Result<SetResult>`:
`ReadThen::new(ZclAction::read(..), |values, meta| ..)`; in a `/set` converter
`ReadThen::for_set(set, read, |values, set| ..)`, whose continuation gets the converter's
`SetMeta` again, so it can call the converter's own helpers; `.optional()` to continue without values
when the read fails, `.from_member()` to read a group's member, `.options(..)`; `.into()` gives the
`Action`; `light::read_after(ms, cluster, attributes)` for herdsman's `await utils.sleep(ms);
await getEntityOrFirstGroupMember(entity).read(..)`), `Wait` (`await utils.sleep(ms)`, unlike
`Delayed`'s `setTimeout`), `SetDeviceField` with `DeviceField::EntityMeta` (herdsman
`entity.meta[key]` of the endpoint or group, read with `SetMeta::entity_meta`), `Delayed`, `Optional`, `WithOptions` (profile, send policy, `disable_recovery`), `ScaledReporting`, `ForEachEndpoint`, `ExpectRead`,
`ExpectStatus`, `Scene`, `MembersState`, `ReadResult`, `PublishState`, `PublishBefore`, `Timer`,
`CancelTimers`, `AttachCluster`, `IfFirmware`, `IfDevice`, `ReadInBatches`, `Try`,
`Retry`, `OnStatus`, `Fail`.

Derived variants (`Optional`, `IfDevice`, `IfFirmware`, `ForEachEndpoint`, `Restore`, `ExpectRead`, `ReadResult`, `ScaledReporting`, `ReadInBatches`, `EnsureIasEnrollment`) are data that `Action::lower` (`devices/src/action/lower/`)
turns into core actions (`then::computed` for a step decided when it runs, `device_step` for one
a group skips); the executor implements only the core set. A new composite is a variant plus a
`lower` arm, never an executor arm.

A new variant is justified only when it is vendor neutral (a herdsman API, not a device quirk),
and it needs all of:

1. a doc comment naming the herdsman equivalent;
2. preferably an arm in `Action::lower` (`devices/src/action/lower/`) building it from core
   actions; only a new primitive gets a one-line arm in `Zigbee::execute_boxed`
   (`crates/zigbee/src/execute/mod.rs`) calling a handler in the matching file of
   `crates/zigbee/src/execute/` (`zcl.rs`, `control.rs`, `device.rs`). Actions run for a device or
   a group (`Target`): decide what the variant does for a group too, the same steps or skipped
   (`device_step` when lowered, `device_only(..)` in the executor) when it only makes sense for
   one device (binding, reporting, the device record). Never add a second executor;
3. when it contains other actions: an arm in `Action::map_children`, which every traversal of
   the action tree (`with_default_endpoint`, ...) uses;
4. a Rhai builder in `script/modules/zcl.rs` if scripts need it;
5. a test.

Raw frames: commands herdsman can't parse arrive as `MessageType::Raw` with an empty `data`.
Read the frame with `msg.frame()`. Don't copy bytes into `msg.data`.

## 6. Size and shape

* Functions stay under ~80 lines. Split long converters into named steps: parse / validate the
  input, compute, build actions or the state payload (see `light/tz/brightness.rs`: `requested_brightness`,
  `on_level_brightness`, `level_actions`).
* Files stay under ~500 lines; split by feature (section 2).
* Use the smallest visibility that compiles: `pub` only for what `script/modules` or another
  layer calls, `pub(super)` for helpers shared within a module, private otherwise.
* Use enums, not strings, for closed sets (`MessageType`, `DeviceType`, `InterviewState`,
  `OnOff`, `thermostat::Setpoint`).

## 7. Lints (`[lints]` in Cargo.toml, `clippy.toml`)

`cargo clippy --all-targets` must report 0 warnings. In particular:

* No `unwrap()` outside tests. `expect("...")` only for real invariants, with a message stating
  the invariant.
* Narrowing integer casts: `T::try_from(v)` with an error or a fallback for anything from JSON,
  frames, scripts or the database. `#[expect(clippy::cast_possible_truncation, reason = "...")]`
  only for deliberate conversions (float math with JavaScript semantics, wrapping wire values),
  on the function, and **always with a `reason`**.
* No `println!` / `dbg!`; log with `tracing`.

## 8. Tests

* Device tests go in `devices/src/tests/<brand>.rs`. Once that passes ~500 lines, make it a
  directory `tests/<brand>/` with one file per area (like `tests/sonoff/{sensors,switch,power}.rs`)
  and shared helpers in its `mod.rs`.
* Use the shared helpers of `tests/mod.rs` (`registry`, `device`, `msg`, `convert`, `set_with`,
  `cmd`, ...). Don't redefine them per file.
* Pure helpers (parsers, payload builders) get unit tests next to the code.
* Expected values come from the herdsman source or its tests, not from your own output.

## 9. Before you're done

```bash
cargo fmt --check
cargo clippy --all-targets    # 0 warnings
cargo test
```

Then check the structure of what you added against sections 1–8: new files are in the right
place and under the size limits, no helper was duplicated, no per-device state or timers live
outside the store, and every `#[expect]` has a reason.
