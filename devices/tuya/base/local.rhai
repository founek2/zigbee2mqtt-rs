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
