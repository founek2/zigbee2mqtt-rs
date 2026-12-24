// Converters local to herdsman's src/devices/diyruz.ts (`fzLocal`) that several definitions
// share. Scripts use them with `import "local";` as `local::fz_keypad20_battery()`.

// fzLocal.keypad20_battery: `mainsVoltage` / 10 as the voltage, the battery by herdsman's
// "3V_2100" curve of that value (deprecated volts, so the curve, in mV, gives 0 for it)
fn fz_keypad20_battery() {
    #{ cluster: "genPowerCfg", types: ["readResponse", "attributeReport"],
       convert: |msg, meta| {
           let voltage = msg.data.mainsVoltage;
           if voltage == () { return (); }
           let voltage = voltage.to_float() / 10.0;
           #{ battery: battery_voltage_to_percentage(voltage, "3V_2100"), voltage: voltage }
       } }
}

// `list[index]`: undefined (nothing published) for an index the list doesn't have
fn nth(list, index) {
    if is_integer(index) && index >= 0 && index < list.len() { list[index] } else { () }
}

// The `convertSet` of the DIYRuZ settings converters: `getFromLookup(rawValue, {OFF: 0, ON: 1},
// Number(rawValue))` (or `lookup` for the key) written as attribute `id` of `cluster` (a value
// of `lookup` as it is, a numeric string), the value set published as it was given
fn write_setting(cluster, id, type, key, raw, lookup) {
    let value = get_from_lookup(raw, if lookup == () { #{ OFF: 0, ON: 1 } } else { lookup }, js_number(raw));
    let state = #{};
    state[key] = raw;
    #{ actions: [zcl::write(cluster, id, type, value)], state: state }
}

// fzLocal.diyruz_freepad_clicks: presentValue is the number of clicks (0 hold, 255 release)
fn fz_freepad_clicks() {
    #{ cluster: "genMultistateInput", types: ["readResponse", "attributeReport"],
       convert: |msg, meta| {
           // no presentValue means no button press, not "many_undefined"
           let clicks = msg.data.presentValue;
           if clicks == () { return (); }
           let button = get_key(meta.endpoints, msg.endpoint);
           let action = switch clicks { 0 => "hold", 1 => "single", 2 => "double", 3 => "triple", 4 => "quadruple", 255 => "release", _ => `many_${clicks}` };
           #{ action: `${button}_${action}` }
       } }
}

// fzLocal.diyruz_freepad_config
fn fz_freepad_config() {
    #{ cluster: "genOnOffSwitchCfg", types: ["readResponse"],
       convert: |msg, meta| {
           let button = get_key(meta.endpoints, msg.endpoint);
           let result = #{};
           let switch_type = nth(["toggle", "momentary", "multifunction"], msg.data.switchType);
           let switch_actions = nth(["on", "off", "toggle"], msg.data.switchActions);
           if switch_type != () { result[`switch_type_${button}`] = switch_type; }
           if switch_actions != () { result[`switch_actions_${button}`] = switch_actions; }
           result
       } }
}

// tzLocal.diyruz_freepad_on_off_config (switchType isn't writable: herdsman refuses the write)
fn tz_freepad_on_off_config() {
    #{ key: ["switch_type", "switch_actions"],
       convert_set: |key, value, meta| {
           let int_val = js_number(value);
           let attribute = if key == "switch_type" {
               ["switchType", get_from_lookup(value, #{ toggle: 0, momentary: 1, multifunction: 2 }, int_val)]
           } else {
               ["switchActions", get_from_lookup(value, #{ on: 0, off: 1, toggle: 2 }, int_val)]
           };
           let state = #{};
           state[key] = value;
           #{ actions: [zcl::write("genOnOffSwitchCfg", [attribute])], state: state }
       },
       convert_get: |key, meta| [zcl::read("genOnOffSwitchCfg", ["switchType", "switchActions"])] }
}

// The FreePads' configure: genPowerCfg reporting on legacy PM2 firmwares (application version
// below 3), and genMultistateInput bound on each endpoint that sends it. herdsman doesn't await
// those binds (`forEach(async ..)`), so one that fails doesn't fail the configure.
fn configure_freepad() {
    [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::computed(|meta| {
            let version = meta.device.app_version;
            let actions = [];
            if version != () && version < 3 {
                actions.push(zcl::report("genPowerCfg", [
                    #{ attribute: "batteryPercentageRemaining", min: 0, max: 3600, change: 0 },
                    #{ attribute: "batteryVoltage", min: 0, max: 3600, change: 0 },
                ], #{ endpoint: 1 }));
            }
            actions + meta.device.endpoints
                .filter(|ep| 18 in ep.output_clusters)
                .map(|ep| zcl::optional(zcl::bind("genMultistateInput", #{ endpoint: ep.id })))
        }),
    ]
}

// The FreePads' switch_type / switch_actions of buttons 1 to `count`
fn freepad_switch_exposes(count) {
    let features = [];
    for i in 1..=count {
        let ep = `button_${i}`;
        features.push(e::enum_("switch_type", access::ALL, ["toggle", "momentary", "multifunction"]).with_endpoint(ep));
        features.push(e::enum_("switch_actions", access::ALL, ["on", "off", "toggle"]).with_endpoint(ep));
    }
    features
}
