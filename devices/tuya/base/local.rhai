// Converters local to herdsman's src/devices/tuya.ts (`fzLocal` / `tzLocal`) that several
// definitions share. Scripts use them with `import "local";` as `local::fz_ts0201_battery()`.

// fzLocal.TS0201_battery: fz.battery, without the 200 % reports these sensors send below 3 V
// (zigbee2mqtt issue 11470, herdsman-converters pull 8246), except SEDEA eTH730
fn fz_ts0201_battery() {
    #{ cluster: "genPowerCfg", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let d = msg.data;
           if d.batteryPercentageRemaining == 200 && d.batteryVoltage != () && d.batteryVoltage < 30
               && meta.device.manufacturer_name != "_TZ3000_lqmvrwa2" {
               return ();
           }
           fz::battery().convert(msg, meta)
       } }
}

// fzLocal.ZM35HQ_attr: occupancy of `zoneStatus` (fz.ias_occupancy_alarm_1_report), PIR
// sensitivity and keep time (attribute 0xF001, not in herdsman's ssIasZone)
fn fz_zm35hq_attr() {
    #{ cluster: "ssIasZone", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let d = msg.data;
           let result = #{};
           if d.zoneStatus != () {
               let occupancy = fz::ias_occupancy_alarm_1_report().convert(msg, meta);
               if occupancy != () { result += occupancy; }
           }
           // lookup[value]: undefined (left out) for other values
           if d.currentZoneSensitivityLevel != () {
               let sensitivity = switch d.currentZoneSensitivityLevel { 0 => "low", 1 => "medium", 2 => "high" };
               if sensitivity != () { result.sensitivity = sensitivity; }
           }
           if d["61441"] != () {
               let keep_time = switch d["61441"] { 0 => 30, 1 => 60, 2 => 120 };
               if keep_time != () { result.keep_time = keep_time; }
           }
           result
       } }
}

// tzLocal.ZM35HQ_attr: writes PIR sensitivity and keep time (no state: the device reports them);
// the get also reads `zoneStatus`, as reading may interfere with occupancy changes
fn tz_zm35hq_attr() {
    #{ key: ["sensitivity", "keep_time"],
       convert_set: |key, value, meta| {
           if key == "sensitivity" {
               let level = get_from_lookup(value, [["low", 0], ["medium", 1], ["high", 2]]);
               [zcl::write("ssIasZone", "currentZoneSensitivityLevel", "uint8", level)]
           } else {
               let keep_time = get_from_lookup(value, #{ "30": 0, "60": 1, "120": 2 });
               [zcl::write("ssIasZone", 61441, "uint8", keep_time)]
           }
       },
       convert_get: |key, meta| [zcl::read("ssIasZone", ["currentZoneSensitivityLevel", 61441, "zoneStatus"])] }
}

// fzLocal.scenes_recall_scene_65029: `scene_<id>`, the id the last byte of the frame (the first
// of model `005f0c3b`). An attribute report has no bytes: herdsman indexes the decoded object,
// which gives `scene_undefined` (or attribute `0` for `005f0c3b`).
fn fz_scenes_recall_scene_65029() {
    #{ cluster: "65029", types: ["raw", "attributeReport"],
       convert: |msg, meta| {
           let first = meta.device.model_id == "005f0c3b";
           let id = if msg.type == "raw" {
               let raw = msg.data.raw;
               if raw.is_empty() { () } else if first { raw[0] } else { raw[raw.len() - 1] }
           } else if first {
               msg.data["0"]
           } else {
               ()
           };
           #{ action: if id == () { "scene_undefined" } else { `scene_${id}` } }
       } }
}

// fzLocal.TS0726_action: a scene button press (`commandTuyaAction`) as `scene_<endpoint>`
fn fz_ts0726_action() {
    #{ cluster: "genOnOff", types: ["commandTuyaAction"],
       convert: |msg, meta| #{ action: `scene_${msg.endpoint}` } }
}

// tzLocal.TS0726_switch_mode (set only): switch / scene, cluster 0xE001 attribute 0xD020
fn tz_ts0726_switch_mode() {
    #{ key: ["switch_mode"],
       convert_set: |key, value, meta| #{
           actions: [zcl::write("manuSpecificTuya3", 53280, "enum8", get_from_lookup(value, [["switch", 0], ["scene", 1]]))],
           state: #{ switch_mode: value },
       } }
}

// `Number(v) || fallback`
fn js_or(v, fallback) {
    let n = js_number(v);
    if n.is_nan() || n == 0.0 { fallback } else { n }
}

// `utils.mapNumberRange(value, fromLow, fromHigh, toLow, toHigh)` (precision 0: Math.round)
fn map_number_range(value, from_low, from_high, to_low, to_high) {
    math_round(to_low + (value - from_low) * (to_high - to_low) * 1.0 / (from_high - from_low))
}

fn open_or_closed(position) { if position == 0 { "CLOSE" } else { "OPEN" } }

fn invert_top_rail_option() {
    e::binary("invert_top_rail", access::SET, true, false).with_description("Invert the top rail so that 'open' (position 100) raises the rail instead of lowering it; default false keeps the upstream convention (position 100 = down).")
}

// TS0301_dual_rail_2: one motor moves two rails, the bottom over 50..100 %, the top over 0..50 %
fn fz_dual_rail() {
    #{ cluster: "closuresWindowCovering", types: ["attributeReport", "readResponse"],
       options: [invert_top_rail_option()],
       convert: |msg, meta| {
           let n = msg.data.currentPositionLiftPercentage;
           if n == () || n > 100 { return (); }
           let bottom = if n < 50 { 0 } else { math_round(map_number_range(n, 50, 100, 0, 100)) };
           let top = if n > 50 { 0 } else { math_round(map_number_range(n, 0, 50, 0, 100)) };
           if meta.options.invert_top_rail == true { top = 100 - top; }
           #{ position: n, state: open_or_closed(n), position_bottom: bottom, state_bottom: open_or_closed(bottom),
              position_top: top, state_top: open_or_closed(top) }
       } }
}

fn go_to_lift(lift) {
    let l = math_round(lift);
    zcl::command("closuresWindowCovering", "goToLiftPercentage",
        #{ percentageliftvalue: if l < 0 { 0 } else if l > 100 { 100 } else { l } })
}

fn tz_dual_rail() {
    #{ key: ["state", "position"],
       options: [invert_top_rail_option()],
       convert_set: |key, value, meta| {
           let ep = meta.endpoint_name;
           let invert = meta.options.invert_top_rail == true;
           if key == "position" {
               assert_number(value, key);
               let lift = if ep == "bottom" { if value == 0 { 0 } else { map_number_range(value, 0, 100, 50, 100) } }
                   else if ep == "top" { map_number_range(if invert { 100 - value } else { value }, 0, 100, 0, 50) }
                   else { value };
               return [go_to_lift(lift)];
           }
           let cmd = js_string(value).to_upper();
           if cmd == "STOP" { return [zcl::command("closuresWindowCovering", "stop", #{})]; }
           let open = cmd == "OPEN";
           if ep == "bottom" { [go_to_lift(if open { 100 } else { 0 })] }
           else if ep == "top" {
               let end = if invert { if open { 0 } else { 100 } } else if open { 100 } else { 0 };
               [go_to_lift(map_number_range(end, 0, 100, 0, 50))]
           } else { [zcl::command("closuresWindowCovering", if open { "upOpen" } else { "downClose" }, #{})] }
       },
       convert_get: |key, meta| [zcl::read("closuresWindowCovering", ["currentPositionLiftPercentage"])] }
}

// ZT08: answers the time request itself, then sets the clock's 24 h format (dp 17), best effort
fn fz_zt08_clock_sync() {
    extend(#{ responders: [#{ cluster: "manuSpecificTuya", types: ["commandMcuSyncTime"],
        respond: |msg, meta| [tuya::sync_time(), zcl::wait(500), zcl::optional(tuya::send_dp(17, tuya::DP_BOOL, false))] }] })
}

// TS110E_1gang_2 `countdown`: seconds as a little endian uint32
fn tz_ts110e_countdown() {
    #{ key: ["countdown"],
       convert_set: |key, value, meta| {
           assert_number(value);
           let data = buffer::alloc(4);
           data.write_uint32_le(value, 0);
           [zcl::command("genOnOff", "tuyaCountdown", #{ data: data })]
       } }
}

// TS011F_with_threshold: `[id, on/off, threshold (uint16 BE)]` entries of setOptions2 (0xe6) and
// setOptions3 (0xe7) reports
fn fz_ts011f_thresholds() {
    #{ cluster: "manuSpecificTuya3", types: ["raw"],
       convert: |msg, meta| {
           let raw = msg.data.raw;
           let command = raw.byte(2);
           if command != 0xe6 && command != 0xe7 { return (); }
           let values = #{};
           let i = 3;
           while i < raw.len() {
               values[js_string(raw.read_uint8(i))] = [raw.read_uint8(i + 1), raw.read_uint16_be(i + 2)];
               i += 4;
           }
           let on_off = |v| switch v { 0 => "OFF", 1 => "ON" };
           let r = #{};
           let names = if command == 0xe6 { [["5", "temperature"], ["7", "power"]] }
               else { [["1", "over_current"], ["3", "over_voltage"], ["4", "under_voltage"]] };
           for n in names {
               let v = values[n[0]];
               if v == () {
                   // herdsman reads setOptions3's entries unchecked
                   if command == 0xe7 { throw `Cannot read properties of undefined (reading '1')`; }
                   continue;
               }
               r[`${n[1]}_threshold`] = v[1];
               let breaker = on_off.call(v[0]);
               if breaker != () { r[`${n[1]}_breaker`] = breaker; }
           }
           r
       } }
}

// the thresholds' setter: the other half of the entry comes from the state
fn tz_ts011f_thresholds() {
    let keys = [];
    for n in ["temperature", "power", "over_current", "over_voltage", "under_voltage"] {
        keys.push(`${n}_threshold`);
        keys.push(`${n}_breaker`);
    }
    #{ key: keys,
       convert_set: |key, value, meta| {
           let on_off = [["on", 1], ["off", 0]];
           let kind = if key.ends_with("_threshold") { "threshold" } else { "breaker" };
           let name = key.sub_string(0, key.len() - kind.len() - 1);
           let id = switch name { "temperature" => 5, "power" => 7, "over_current" => 1, "over_voltage" => 3, _ => 4 };
           let command = if id == 5 || id == 7 { "setOptions2" } else { "setOptions3" };
           // herdsman names the power and under voltage values after their breakers
           let label = switch name { "power" => "power_breaker", "under_voltage" => if kind == "breaker" { "under_voltage_breaker" } else { "under_voltage_threshold" }, _ => `${name}_threshold` };
           let data = if kind == "threshold" {
               let state = get_from_lookup(meta.state[`${name}_breaker`], on_off);
               let threshold = to_number(value, label);
               if name == "over_voltage" {
                   let buf = buffer::alloc(4);
                   buf.write_uint8(3, 0);
                   buf.write_uint8(state, 1);
                   buf.write_uint16_be(threshold, 2);
                   buf
               } else { buffer::from([id, state, 0, threshold]) }
           } else {
               let threshold = to_number(meta.state[`${name}_threshold`], label);
               buffer::from([id, get_from_lookup(value, on_off), 0, threshold])
           };
           [zcl::command("manuSpecificTuya3", command, #{ data: data })]
       } }
}

// TS0601_knob_dimmer_switch `group_id`: the group through the miboxer zone command
fn tz_miboxer_group() {
    #{ key: ["group_id"],
       convert_set: |key, value, meta| [zcl::command("genGroups", "miboxerSetZones", #{ zones: [#{ zoneNum: 1, groupId: js_number(value) }] })] }
}

// HZ-WT02: the countdown of a 0x0a report in minutes; set in seconds
fn fz_hz_wt02_countdown() {
    #{ cluster: "manuSpecificTuyaE001", types: ["raw"],
       convert: |msg, meta| {
           let raw = msg.data.raw;
           if raw.len() > 10 && raw.byte(2) == 0x0a && raw.byte(7) == 0x0b && (raw.byte(6) == 5 || raw.byte(6) == 6) {
               #{ countdown: raw.read_uint32_be(8) / 60.0 }
           }
       } }
}

fn tz_hz_wt02_countdown() {
    #{ key: ["water_countdown"],
       convert_set: |key, value, meta| {
           assert_number(value);
           let data = buffer::alloc(5);
           data.write_uint32_be(value * 60, 1);
           data[0] = 0x0b;
           [zcl::command("manuSpecificTuyaE001", "setCountdown", #{ data: data })]
       } }
}

// TS0601_smart_scene_knob: buttons 2..4 send to the groups 20, 40, 60 above button 1's
const KNOB_UNASSIGNED = "unassigned";
const KNOB_WAITING = "waiting_button_1";
const KNOB_READY = "ready";

fn knob_button(group_id, base_group_id) {
    if !js_truthy(base_group_id) || !js_truthy(group_id) { return (); }
    let offset = group_id - base_group_id;
    if offset >= 0 && offset % 20 == 0 {
        let button = (offset - offset % 20) / 20 + 1;
        if button >= 1 && button <= 4 { return button; }
    }
    ()
}

fn knob_status(meta) {
    let status = meta.state.assignment_status;
    if js_truthy(status) { status } else { global::KNOB_UNASSIGNED }
}

// the result for a press of `kind` (`light`, `curtain`) with `action` and the values to publish;
// `fallback` when the buttons aren't assigned
fn knob_result(msg, meta, kind, action, values, fallback) {
    let group_id = msg.group_id;
    let status = knob_status(meta);
    let base = meta.state.base_group_id;
    let button = if status == global::KNOB_WAITING { 1 }
        else if status == global::KNOB_READY && js_truthy(base) {
            let b = knob_button(group_id, base);
            if b == () { return (); }
            b
        } else { return fallback; };
    let r = values;
    if status == global::KNOB_WAITING {
        r.base_group_id = group_id;
        r.assignment_status = global::KNOB_READY;
    }
    r.action = `${kind}_${button}_${action}`;
    r.action_group = group_id;
    r.action_button = button;
    r
}

// `_up` / `_down` from the change of `value` against the state's `key`
fn knob_direction(meta, key, value, rising) {
    let prev = meta.state[key];
    if prev == () { return ""; }
    if value > prev { rising } else if value < prev { if rising == "_up" { "_down" } else { "_up" } }
    else { let d = meta.state[`${key}_direction`]; if js_truthy(d) { d } else { "" } }
}

fn fz_knob_light_on_off() {
    #{ cluster: "genOnOff", types: ["commandOn", "commandOff"],
       convert: |msg, meta| {
           if msg.group_id == 0 { return (); }
           let command = if msg.type == "commandOn" { "on" } else { "off" };
           knob_result(msg, meta, "light", command, #{},
               #{ action_group: msg.group_id, assignment_status: global::KNOB_UNASSIGNED })
       } }
}

fn fz_knob_light_brightness() {
    #{ cluster: "genLevelCtrl", types: ["commandMoveToLevelWithOnOff", "commandMoveToLevel"],
       convert: |msg, meta| {
           if msg.group_id == 0 { return (); }
           let level = msg.data.level;
           let direction = knob_direction(meta, "brightness", level, "_up");
           knob_result(msg, meta, "light", `brightness${direction}`,
               #{ brightness: level, brightness_direction: direction },
               #{ action_group: msg.group_id, brightness: level })
       } }
}

// a higher mired is warmer: down
fn fz_knob_light_color_temp() {
    #{ cluster: "lightingColorCtrl", types: ["commandMoveToColorTemp"],
       convert: |msg, meta| {
           if msg.group_id == 0 { return (); }
           let colortemp = msg.data.colortemp;
           let direction = knob_direction(meta, "color_temp", colortemp, "_down");
           knob_result(msg, meta, "light", `colortemp${direction}`,
               #{ color_temp: colortemp, color_temp_direction: direction },
               #{ action_group: msg.group_id, color_temp: colortemp })
       } }
}

// dp 1: 0 start, 2 stop; dp 2: the position (int32 BE)
fn fz_knob_curtain() {
    #{ cluster: "manuSpecificTuya", types: ["commandDataRequest"],
       convert: |msg, meta| {
           if msg.group_id == 0 { return (); }
           let dp_values = msg.data.dpValues;
           if dp_values == () || dp_values.is_empty() { return (); }
           let dp = dp_values[0].dp;
           let data = dp_values[0].data;
           let action = ();
           let position = ();
           if dp == 1 {
               action = switch data.byte(0) { 0 => "start", 2 => "stop" };
           } else if dp == 2 {
               position = (data.byte(0) << 24) | (data.byte(1) << 16) | (data.byte(2) << 8) | data.byte(3);
               if position >= 0x80000000 { position -= 0x100000000; }
               let prev = meta.state.curtain_position;
               action = if prev == () { "position" }
                   else if position > prev { "position_open" }
                   else if position < prev { "position_close" }
                   else {
                       let d = meta.state.curtain_position_direction;
                       if js_truthy(d) { `position${d}` } else { "position" }
                   };
           }
           if action == () { return (); }
           let result = #{ action_group: msg.group_id };
           if position != () {
               result.curtain_position = position;
               if action.contains("_open") { result.curtain_position_direction = "_open"; }
               else if action.contains("_close") { result.curtain_position_direction = "_close"; }
           }
           knob_result(msg, meta, "curtain", action, result, result)
       } }
}

// dp 102 `[1, 1, mode, name (12 bytes, utf8), slot suffix]` with seq 0x10 + slot - 1
fn knob_bind_slot(slot, mode) {
    let name = switch mode { 3 => "Light", 4 => "Curtain", _ => "Scene" };
    let payload = buffer::from([1, 1, mode]);
    for c in `${name} ${slot}`.to_chars() { payload.push(c.to_int()); }
    while payload.len() < 15 { payload.push(0); }
    let suffix = buffer::from([0xff, 0xff, 0xff, 0xff]);
    suffix[slot - 1] = slot;
    tuya::send_dp(102, tuya::DP_RAW, payload + suffix, #{ seq: 0x10 + slot - 1 })
}

fn tz_knob_bind_all() {
    #{ key: ["bind_all_scene", "bind_all_light", "bind_all_curtain"],
       convert_set: |key, value, meta| {
           let mode = switch key { "bind_all_light" => 3, "bind_all_curtain" => 4, _ => 1 };
           let actions = [];
           for slot in 1..=4 {
               actions.push(knob_bind_slot(slot, mode));
               if slot < 4 { actions.push(zcl::wait(500)); }
           }
           // the scene mode doesn't use the groups
           if key != "bind_all_scene" && (meta.state.assignment_status != global::KNOB_READY || !js_truthy(meta.state.base_group_id)) {
               return #{ actions: actions, state: #{ assignment_status: global::KNOB_WAITING } };
           }
           actions
       } }
}

fn tz_knob_assign_button_1() {
    #{ key: ["assign_button_1"],
       convert_set: |key, value, meta| #{ actions: [], state: #{ assignment_status: global::KNOB_WAITING } } }
}

fn tz_knob_set_base_group_id() {
    #{ key: ["set_base_group_id"],
       convert_set: |key, value, meta| {
           let id = js_parse_int(value);
           if id.is_nan() || id < 1.0 || id > 65000.0 { return []; }
           #{ actions: [], state: #{ base_group_id: id, assignment_status: global::KNOB_READY } }
       } }
}
