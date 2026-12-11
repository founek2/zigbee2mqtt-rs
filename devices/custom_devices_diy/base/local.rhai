// Converters local to herdsman's src/devices/custom_devices_diy.ts (`fzLocal`) that several
// definitions share. Scripts use them with `import "local";` as `local::fz_dnckat_s00x_buttons()`.

// fzLocal.DNCKAT_S00X_buttons: `release` for onOff 1, `hold` otherwise, per endpoint
fn fz_dnckat_s00x_buttons() {
    #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| #{ action: postfix_with_endpoint_name(if msg.data.onOff == 1 { "release" } else { "hold" }, msg, meta) } }
}

// the name of endpoint `id` (`utils.getKey(model.endpoint(device), id)`), "undefined" without one
fn endpoint_name_of(meta, id) {
    for name in meta.endpoints.keys() { if meta.endpoints[name] == id { return name; } }
    "undefined"
}

// whether endpoint `id` of the device has `cluster` as an input or output cluster
fn supports_cluster(meta, id, cluster) {
    for ep in meta.device.endpoints {
        if ep.id == id { return cluster in ep.input_clusters || cluster in ep.output_clusters; }
    }
    false
}

fn has_endpoint(meta, id) { meta.device.endpoints.some(|ep| ep.id == id) }

// the endpoint a `/set` is for: the named one, else the device's first
fn set_endpoint(meta) {
    if meta.endpoint_name != () && meta.endpoints[meta.endpoint_name] != () { meta.endpoints[meta.endpoint_name] }
    else { meta.device.endpoints[0].id }
}

// fzLocal.CC2530ROUTER_led / CC2530ROUTER_meta
fn fz_cc2530_router_led() {
    #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"], convert: |msg, meta| #{ led: msg.data.onOff == 1 } }
}

fn fz_cc2530_router_meta() {
    #{ cluster: "genBinaryValue", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let r = #{};
           if msg.data.description != () { r.description = msg.data.description; }
           if msg.data.inactiveText != () { r.type = msg.data.inactiveText; }
           if msg.data.presentValue != () { r.rssi = msg.data.presentValue; }
           r
       } }
}

// tzLocal.ptvo_switch_trigger: `trigger` turns on for `value` ms, `interval` sets the report interval
// of onOff (else of genBasic zclVersion on endpoint 1)
fn tz_ptvo_switch_trigger() {
    #{ key: ["trigger", "interval"],
       convert_set: |key, value, meta| {
           assert_number(value, key);
           if key == "trigger" {
               return [zcl::command("genOnOff", "onWithTimedOff", #{ ctrlbits: 0, ontime: math_round(value / 100.0), offwaittime: 0 })];
           }
           if supports_cluster(meta, set_endpoint(meta), 6) {
               [zcl::report("genOnOff", "onOff", value, value, 0)]
           } else if has_endpoint(meta, 1) {
               [zcl::report("genBasic", "zclVersion", value, value, 0, #{ endpoint: 1 })]
           } else {
               []
           }
       } }
}

// fzLocal.ZigUP: the relay and its sensors (attributes 41361..41368 of genOnOff); the DS18B20
// value is published under its ID, as `null` without one
fn fz_zigup() {
    #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let d = msg.data;
           let round = |v, n| if v == () { () } else { precision_round(v, n) };
           let r = #{ state: if d.onOff == 1 { "ON" } else { "OFF" },
                      cpu_temperature: round.call(d["41361"], 2), external_temperature: round.call(d["41362"], 1),
                      external_humidity: round.call(d["41363"], 1), adc_volt: round.call(d["41365"], 3) };
           if d["41364"] != () { r.s0_counts = d["41364"]; }
           if d["41366"] != () { r.dig_input = d["41366"]; }
           let reason = switch js_string(d["41367"]) { "0" => "timer", "1" => "key", "2" => "dig-in" };
           if reason != () { r.reason = reason; }
           let id = "null";
           let value = ();
           if js_truthy(d["41368"]) {
               let parts = d["41368"].split(":");
               id = parts[0];
               value = precision_round(js_parse_float(if parts.len() > 1 { parts[1] } else { () }), 2);
           }
           r[id] = value;
           r
       } }
}

// tzLocal.ZigUP_lock: the LED through the door lock commands
fn tz_zigup_lock() {
    #{ key: ["led"],
       convert_set: |key, value, meta| {
           let command = get_from_lookup(value, [["off", "lockDoor"], ["on", "unlockDoor"], ["toggle", "toggleDoor"]]);
           [zcl::command("closuresDoorLock", command, #{ pincodevalue: [] })]
       } }
}

// fzLocal.multi_zig_sw_battery: from the voltage in 100 mV
fn fz_multi_zig_sw_battery() {
    #{ cluster: "genPowerCfg", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           // NaN (published as null) without the voltage
           if msg.data.batteryVoltage == () { return #{ battery: (), voltage: () }; }
           let voltage = js_number(msg.data.batteryVoltage) * 100;
           let battery = (voltage - 2200) / 8;
           #{ battery: if battery > 100 { 100 } else { battery }, voltage: voltage }
       } }
}

// fzLocal.multi_zig_sw_switch_buttons: `<endpoint name>_<action>`
fn fz_multi_zig_sw_buttons() {
    #{ cluster: "genMultistateInput", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let action = switch msg.data.presentValue { 0 => "release", 1 => "single", 2 => "double", 3 => "triple", 4 => "hold", _ => "undefined" };
           #{ action: `${endpoint_name_of(meta, msg.endpoint)}_${action}` }
       } }
}

// fzLocal.multi_zig_sw_switch_config: `switch_type_<endpoint name>`
fn fz_multi_zig_sw_config() {
    #{ cluster: "genOnOffSwitchCfg", types: ["readResponse", "attributeReport"],
       convert: |msg, meta| {
           let r = #{};
           let name = switch msg.data.switchType { 0 => "switch", 2 => "multi-click" };
           if name != () { r[`switch_type_${endpoint_name_of(meta, msg.endpoint)}`] = name; }
           r
       } }
}

fn tz_multi_zig_sw_switch_type() {
    #{ key: ["switch_type_1", "switch_type_2", "switch_type_3", "switch_type_4"],
       convert_set: |key, value, meta| {
           let r = #{ actions: [zcl::write("genOnOffSwitchCfg", "switchType", "enum8",
               get_from_lookup(value, [["switch", 0], ["multi-click", 2]]))], state: #{} };
           r.state[key] = value;
           r
       },
       convert_get: |key, meta| [zcl::read("genOnOffSwitchCfg", ["switchType"])] }
}

// the name of a ptvo value by its unit
fn ptvo_unit_name(unit) {
    switch unit {
        "C" => "temperature", "%" => "humidity", "m" => "altitude", "Pa" => "pressure", "ppm" => "quality",
        "psize" => "particle_size", "V" => "voltage", "A" => "current", "Wh" => "energy", "W" => "power",
        "Hz" => "frequency", "pf" => "power_factor", "lx" => "illuminance"
    }
}

// fzLocal.ptvo_switch_analog_input: `l<endpoint>`, its brightness on a level endpoint, else the
// value named by the unit and the device ID of its description ("<unit>,<id>")
fn fz_ptvo_analog_input() {
    #{ cluster: "genAnalogInput", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let payload = #{};
           let name = `l${msg.endpoint}`;
           let raw = msg.data.presentValue;
           payload[name] = precision_round(raw, 3);
           if supports_cluster(meta, msg.endpoint, 8) {
               payload[`brightness_${name}`] = raw;
           } else if msg.data.description != () && js_truthy(msg.data.description) {
               let parts = msg.data.description.split(",");
               let unit = parts[0];
               if parts.len() > 1 && js_truthy(parts[1]) { payload[`device_${name}`] = parts[1]; }
               if js_truthy(unit) {
                   let val = precision_round(raw, 1);
                   if (unit == "A" || unit == "pf") && raw < 1 { val = precision_round(raw, 3); }
                   let alt = ();
                   if unit.starts_with("mcpm") || unit.starts_with("ncpm") {
                       alt = if unit.sub_string(4, 1) == "A" { `${unit.sub_string(0, 4)}10` } else { unit };
                       val = precision_round(raw, 2);
                   } else {
                       alt = ptvo_unit_name(unit);
                   }
                   if alt == () && !js_parse_int(unit).is_nan { alt = `val${unit}`; }
                   if alt != () { payload[`${alt}_${name}`] = val; }
               }
           }
           payload
       } }
}

// tzLocal.ptvo_switch_analog_input: `l<n>` written to endpoint n's level, else its analog value
fn tz_ptvo_analog_input() {
    let keys = [];
    for n in 1..=16 { keys.push(`l${n}`); }
    #{ key: keys,
       convert_set: |key, value, meta| {
           let ep = js_parse_int(key.sub_string(1, 2));
           if ep.is_nan || !has_endpoint(meta, ep.to_int()) { return []; }
           let ep = ep.to_int();
           let n = js_number(value);
           if supports_cluster(meta, ep, 8) {
               if n.is_nan { return []; }
               return [zcl::write("genLevelCtrl", "currentLevel", "uint8", n, #{ endpoint: ep })];
           }
           if supports_cluster(meta, ep, 12) {
               if n.is_nan { return []; }
               return [zcl::write("genAnalogInput", "presentValue", "single", n, #{ endpoint: ep })];
           }
           []
       },
       convert_get: |key, meta| {
           let ep = js_parse_int(key.sub_string(1, 2));
           if ep.is_nan || !has_endpoint(meta, ep.to_int()) { return []; }
           [zcl::read("genAnalogInput", ["presentValue", "description"], #{ endpoint: ep.to_int() })]
       } }
}

// fzLocal.ptvo_switch_uart: the text received, as herdsman's `Array.toString()` ("72,105") when
// every code is printable, else the codes
fn fz_ptvo_switch_uart() {
    #{ cluster: "genMultistateValue", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let data = msg.data.stateText;
           if data == () { return #{}; }
           if type_of(data) == "array" && !data.some(|c| c < 32 || c > 127) {
               data = data.map(|c| js_string(c)).reduce(|text, c| if text == () { c } else { `${text},${c}` }) ?? "";
           }
           #{ action: data }
       } }
}

// tzLocal.ptvo_switch_uart: the text written to the first endpoint with genMultistateValue
fn tz_ptvo_switch_uart() {
    #{ key: ["action"],
       convert_set: |key, value, meta| {
           if !js_truthy(value) { return []; }
           for ep in meta.device.endpoints {
               if 20 in ep.input_clusters || 20 in ep.output_clusters {
                   return [zcl::write("genMultistateValue", 14, "char_str", value, #{ endpoint: ep.id })];
               }
           }
           [zcl::write("genMultistateValue", 14, "char_str", value)]
       } }
}
