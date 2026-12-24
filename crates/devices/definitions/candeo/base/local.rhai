// Code local to herdsman's src/devices/candeo.ts shared by its definitions: the external switch
// type and minimum brightness (genBasic attributes with manufacturer code 0x1224), the dimmers'
// configure, the rotary dimmer pro's knob (genOnOff / genLevelCtrl commands from endpoint 2) and
// the switched fused spur's child lock and power on behavior (genOnOff attributes 0x8000 /
// 0x8002). Scripts use them with `import "local";`.

const MANUFACTURER_CODE = 0x1224;
// genBasic
const SWITCH_TYPE = 0x8803;
const MINIMUM_BRIGHTNESS = 0x7809;
const MINIMUM_BRIGHTNESS_OFFSET = 4;
const MINIMUM_BRIGHTNESS_SCALE = 4.6615756;
// genOnOff
const REM_LITE_EP2 = 0x8000;
const CHILD_LOCK = 0x8000;
const POWER_ON_BEHAVIOR = 0x8002;

fn opts() {
    #{ manufacturer_code: global::MANUFACTURER_CODE }
}

fn opts_on(endpoint) {
    #{ manufacturer_code: global::MANUFACTURER_CODE, endpoint: endpoint }
}

// `switchTypeValueLookup`
fn switch_type_value(name) {
    switch name { "momentary" => 0, "toggle" => 1, _ => () }
}

// The external switch type expose, with herdsman's description where it has one
fn switch_type_expose(description) {
    let x = e::enum_("external_switch_type", access::ALL, ["momentary", "toggle"]).with_label("External switch type");
    if description != () { x.with_description(description) } else { x }
}

fn dimmer_exposes() {
    [
        switch_type_expose("Change the type of external switch connected to the device (momentary or toggle).  Power cycle the device after changing this setting to ensure it takes effect."),
        e::numeric("minimum_brightness_level", access::ALL).with_value_min(0).with_value_max(50).with_unit("%").with_value_step(1)
            .with_label("Minimum brightness level")
            .with_description("Set the minimum brightness level for the device (0 - 50, 0 = do not use a minimum brightness level).  Power cycle the device after changing this setting to ensure it takes effect."),
    ]
}

// `fzLocal.switch_type`
fn fz_switch_type() {
    #{ cluster: "genBasic", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let value = msg.data[`${global::SWITCH_TYPE}`];
           if value == () { return (); }
           let name = switch value { 0 => "momentary", 1 => "toggle", _ => "unknown" };
           #{ external_switch_type: name, external_switch_type_numeric: value }
       } }
}

// `tzLocal.switch_type`: a name, or a number as text
fn tz_switch_type() {
    #{ key: ["external_switch_type"],
       convert_set: |key, value, meta| {
           assert_string(value);
           let numeric = switch_type_value(value);
           if numeric == () { numeric = js_parse_int(value); }
           #{ actions: [zcl::write("genBasic", global::SWITCH_TYPE, "uint8", numeric, opts())],
              state: #{ external_switch_type: value } }
       },
       convert_get: |key, meta| [zcl::read("genBasic", [global::SWITCH_TYPE], opts())] }
}

// `fzLocal.minimum_brightness_level`
fn fz_minimum_brightness_level() {
    #{ cluster: "genBasic", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let value = msg.data[`${global::MINIMUM_BRIGHTNESS}`];
           if value == () { return (); }
           #{ minimum_brightness_level: math_round((value - global::MINIMUM_BRIGHTNESS_OFFSET) / global::MINIMUM_BRIGHTNESS_SCALE) }
       } }
}

// `tzLocal.minimum_brightness_level`: 0 to 50 %, written as `4 + round(level * 4.66)`
fn tz_minimum_brightness_level() {
    #{ key: ["minimum_brightness_level"],
       convert_set: |key, value, meta| {
           assert_number(value);
           let level = js_number(value);
           if level != level { return (); }
           if level < 0 { level = 0; }
           if level > 50 { level = 50; }
           let raw = global::MINIMUM_BRIGHTNESS_OFFSET + math_round(level * global::MINIMUM_BRIGHTNESS_SCALE);
           #{ actions: [zcl::write("genBasic", global::MINIMUM_BRIGHTNESS, "uint8", raw, opts())],
              state: #{ minimum_brightness_level: value } }
       },
       convert_get: |key, meta| [zcl::read("genBasic", [global::MINIMUM_BRIGHTNESS], opts())] }
}

// The write and read back of the switch type in a configure
fn configure_switch_type(name, write_endpoint, read_endpoint) {
    [zcl::write("genBasic", global::SWITCH_TYPE, "uint8", switch_type_value(name), opts_on(write_endpoint)),
     zcl::read("genBasic", [global::SWITCH_TYPE], opts_on(read_endpoint))]
}

// The configure of the micro dimmers (C204, C-ZB-DM204, C-ZB-DM204v2, C203): power on
// behavior, on level, transition time and startup level, a momentary switch and the minimum
// brightness at its lowest
fn configure_dimmer() {
    let ep = #{ endpoint: 1 };
    [
        zcl::write("genOnOff", 16387, "enum8", 0xff, ep),
        zcl::read("genOnOff", ["startUpOnOff"], ep),
        zcl::write("genLevelCtrl", 17, "uint8", 0xff, ep),
        zcl::read("genLevelCtrl", ["onLevel"], ep),
        zcl::write("genLevelCtrl", 16, "uint16", 0x0a, ep),
        zcl::read("genLevelCtrl", ["onOffTransitionTime"], ep),
        zcl::write("genLevelCtrl", 16384, "uint8", 0xff, ep),
        zcl::read("genLevelCtrl", ["startUpCurrentLevel"], ep),
    ] + configure_switch_type("momentary", 1, 1) + [
        zcl::write("genBasic", global::MINIMUM_BRIGHTNESS, "uint8", 4, opts_on(1)),
        zcl::read("genBasic", [global::MINIMUM_BRIGHTNESS], opts_on(1)),
    ]
}

// `m.deviceAddCustomCluster("genOnOff", ..)`: the knob's `release` command (0x03)
fn release_command() {
    custom_cluster("genOnOff", 6, #{}, #{ commands: #{ "release": #{ id: 3, parameters: [] } } })
}

// `rd1pKnobActionsMap`
fn knob_action(type_) {
    switch type_ {
        "commandOff" => "double_pressed",
        "commandOn" => "pressed",
        "commandToggle" => "held",
        "commandRelease" => "released",
        "commandMoveWithOnOff" => "started_rotating_",
        "commandStepWithOnOff" => "rotating_",
        "commandStop" => "stopped_rotating",
        _ => "unknown",
    }
}

fn knob_payload(action, msg) {
    let payload = #{ action: action };
    add_action_group(payload, msg);
    payload
}

// `fzLocal.rd1p_knob_rotation`: the direction is appended for a move or step (mode 1: left,
// 0: right)
fn fz_knob_rotation() {
    #{ cluster: "genLevelCtrl", types: ["commandMoveWithOnOff", "commandStepWithOnOff", "commandStop"],
       convert: |msg, meta| {
           if already_processed(msg, meta) { return (); }
           let action = knob_action(msg.type);
           let mode = switch msg.type {
               "commandMoveWithOnOff" => msg.data.movemode,
               "commandStepWithOnOff" => msg.data.stepmode,
               _ => (),
           };
           if mode == 0 || mode == 1 {
               action += if mode == 1 { "left" } else { "right" };
           }
           knob_payload(action, msg)
       } }
}

// `fzLocal.rd1p_knob_press`
fn fz_knob_press() {
    #{ cluster: "genOnOff", types: ["commandOn", "commandOff", "commandToggle", "commandRelease"],
       convert: |msg, meta| {
           if already_processed(msg, meta) { return (); }
           knob_payload(knob_action(msg.type), msg)
       } }
}

fn knob_actions_expose() {
    e::action(["pressed", "double_pressed", "held", "released", "started_rotating_left", "started_rotating_right",
               "rotating_right", "rotating_left", "stopped_rotating"]).with_endpoint("l2")
}

// The knob's commands come from endpoint 2
fn bind_knob() {
    [zcl::bind("genOnOff", #{ endpoint: 2 }), zcl::bind("genLevelCtrl", #{ endpoint: 2 })]
}

// `fzLocal.rd1p_rem_lite_ep2`
fn fz_rem_lite_ep2() {
    #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let value = msg.data[`${global::REM_LITE_EP2}`];
           if value == () { return (); }
           let state = switch value { 0 => "OFF", 1 => "ON", _ => () };
           #{ rem_lite_ep2: state }
       } }
}

// `tzLocal.rd1p_rem_lite_ep2`: herdsman's lookup has lower case keys
fn tz_rem_lite_ep2() {
    #{ key: ["rem_lite_ep2"],
       convert_set: |key, value, meta| #{
           actions: [zcl::write("genOnOff", global::REM_LITE_EP2, "bool", get_from_lookup(value, [["off", false], ["on", true]]))],
           state: #{ rem_lite_ep2: value },
       },
       convert_get: |key, meta| [zcl::read("genOnOff", [global::REM_LITE_EP2])] }
}

// `fzLocal.power_on_behavior`: genOnOff 0x8002
fn fz_power_on_behavior() {
    #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let value = msg.data[`${global::POWER_ON_BEHAVIOR}`];
           if value == () { return (); }
           let payload = #{};
           payload[postfix_with_endpoint_name("power_on_behavior", msg, meta)] = switch value { 0 => "off", 1 => "on", 2 => "previous", _ => () };
           payload
       } }
}

// `fzLocal.child_lock`
fn fz_child_lock() {
    #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let value = msg.data[`${global::CHILD_LOCK}`];
           if value == () { return (); }
           #{ child_lock: switch value { 0 => "UNLOCK", 1 => "LOCK", _ => () } }
       } }
}

// `tzLocal.on_off` and `tzLocal.on_with_timed_off`: the child lock is set again after each
// command when the `enforce_child_lock` option is ON, and read back
fn child_lock_after(meta) {
    let actions = [];
    if meta.options.enforce_child_lock == "ON" {
        actions.push(zcl::write("genOnOff", global::CHILD_LOCK, "bool", true));
    }
    actions.push(zcl::read("genOnOff", [global::CHILD_LOCK]));
    actions
}

fn tz_on_off() {
    #{ key: ["state", "on_time", "off_wait_time"],
       convert_set: |key, value, meta| {
           let result = tz::on_off().convert_set(key, value, meta);
           result.actions += child_lock_after(meta);
           result
       } }
}

// with `on_time` (tenths of a second here) a plain ON first, then the timed ON in seconds
fn tz_on_with_timed_off() {
    #{ key: ["state", "on_time", "off_wait_time"],
       options: [e::binary("enforce_child_lock", access::SET, "ON", "OFF")
           .with_description("When set to ON, the child lock will be automatically enabled after every on or off command")
           .with_category("config")],
       convert_set: |key, value, meta| {
           let actions = [];
           let m = meta;
           if meta.message.on_time != () {
               assert_number(meta.message.on_time, "on_time");
               let on_time = meta.message.on_time;
               m.message = #{ state: "ON" };
               actions += tz::on_off().convert_set(key, value, m).actions;
               m.message = #{ state: "ON", on_time: on_time / 10.0 };
           }
           let result = tz::on_off().convert_set(key, value, m);
           result.actions = actions + result.actions + child_lock_after(meta);
           result
       } }
}

// `tzLocal.power_on_behavior`
fn tz_power_on_behavior() {
    #{ key: ["power_on_behavior"],
       convert_set: |key, value, meta| {
           assert_string(value, key);
           let v = value.to_lower();
           #{ actions: [zcl::write("genOnOff", global::POWER_ON_BEHAVIOR, "enum8", get_from_lookup(v, [["off", 0], ["on", 1], ["previous", 2]]))],
              state: #{ power_on_behavior: v } }
       },
       convert_get: |key, meta| [zcl::read("genOnOff", [global::POWER_ON_BEHAVIOR])] }
}

// `tzLocal.child_lock`
fn tz_child_lock() {
    #{ key: ["child_lock"],
       convert_set: |key, value, meta| #{
           actions: [zcl::write("genOnOff", global::CHILD_LOCK, "bool", get_from_lookup(value, [["lock", true], ["unlock", false]]))],
           state: #{ child_lock: value },
       },
       convert_get: |key, meta| [zcl::read("genOnOff", [global::CHILD_LOCK])] }
}
