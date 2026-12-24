// AduroSmart extends of lib/adurosmart.ts written in Rhai. Scripts use them with
// `import "local";`.

// The remoteKey cluster of remote(actionLookup): its reportKey command
fn remote_key_cluster() {
    custom_cluster("remoteKey", 0xfccc, #{}, #{
        commands: #{
            reportKey: #{ id: 0x00, parameters: [
                #{ name: "key1Value", type: "uint8" },
                #{ name: "key2Value", type: "uint8" },
                #{ name: "keyMode", type: "uint8" },
            ] },
        },
    })
}

// remote(actionLookup) without its cluster: the action of key2Value (`actions[i]` for key i),
// remoteKey bound on endpoint 1
fn remote(actions) {
    extend(#{
        exposes: [e::action(actions)],
        from_zigbee: [#{ cluster: "remoteKey", types: ["commandReportKey"],
            convert: |msg, meta| {
                let key = msg.data.key2Value;
                if type_of(key) == "i64" && key >= 0 && key < actions.len() {
                    #{ action: actions[key] }
                } else {
                    ()
                }
            } }],
        configure: [zcl::bind("remoteKey", #{ endpoint: 1 })],
    })
}

// dimmerRemote()
fn dimmer_remote() { remote(["on", "up", "down", "off"]) }

// sceneRemote()
fn scene_remote() { remote(["toggle", "button_1", "button_2", "button_3"]) }

// accelerometer() of multiContactSensor(): the X, Y and Z acceleration of the reportAccelerometer
// command, accelerometerMeasurement bound on endpoint 1
fn accelerometer() {
    // herdsman's `Math.round(((value >> 2) * 977) / 1000 + 0.5)`
    let acceleration = |value| math_round(((value ?? 0) >> 2) * 977 / 1000.0 + 0.5);
    [
        custom_cluster("accelerometerMeasurement", 0xfcc1, #{}, #{ manufacturer_code: 4653,
            commands_response: #{ reportAccelerometer: #{ id: 0x0a, parameters: [
                #{ name: "attr0Enum", type: "uint16" },
                #{ name: "attr0ValueType", type: "uint8" },
                #{ name: "accelerometerXValue", type: "int16" },
                #{ name: "attr1Enum", type: "uint16" },
                #{ name: "attr1ValueType", type: "uint8" },
                #{ name: "accelerometerYValue", type: "int16" },
                #{ name: "attr2Enum", type: "uint16" },
                #{ name: "attr2ValueType", type: "uint8" },
                #{ name: "accelerometerZValue", type: "int16" },
            ] } } }),
        extend(#{
            exposes: [e::numeric("x_axis", access::STATE).with_description("X-axis acceleration"),
                e::numeric("y_axis", access::STATE).with_description("Y-axis acceleration"),
                e::numeric("z_axis", access::STATE).with_description("Z-axis acceleration")],
            from_zigbee: [#{ cluster: "accelerometerMeasurement", types: ["commandReportAccelerometer"],
                convert: |msg, meta| #{
                    x_axis: acceleration.call(msg.data.accelerometerXValue),
                    y_axis: acceleration.call(msg.data.accelerometerYValue),
                    z_axis: acceleration.call(msg.data.accelerometerZValue),
                } }],
            configure: [zcl::bind("accelerometerMeasurement", #{ endpoint: 1 })],
        }),
    ]
}

// The dimmer settings of 81883 (`dimmerLoadControlMode`, `dimmerSwitchMode`, ..): a genBasic
// attribute of the dimmer, read at configure (a failure is only logged). `values` lists the names
// of the attribute's values 0, 1, .. (an enum, reported as `<name>` plus `<name>_numeric`), `()`
// for a number (reported only as `<name>_numeric`, as in herdsman).
fn dimmer_setting(name, attribute, type, values, expose, has_get, what) {
    let settings = #{
        exposes: [expose],
        from_zigbee: [#{ cluster: "genBasic", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let value = msg.data[`${attribute}`];
                if !(`${attribute}` in msg.data) { return (); }
                let result = #{};
                if values != () {
                    let index = if type_of(value) == "i64" { value } else { -1 };
                    result[name] = if index >= 0 && index < values.len() { values[index] } else { "unknown" };
                }
                result[`${name}_numeric`] = value;
                result
            } }],
        to_zigbee: [#{ key: [name],
            convert_set: |key, value, meta| {
                let number = value;
                if values != () {
                    assert_string(value);
                    let index = values.index_of(value);
                    number = if index >= 0 { index } else { js_parse_int(value) };
                }
                let state = #{};
                state[name] = value;
                #{ actions: [zcl::write("genBasic", attribute, type, number)], state: state }
            } }],
        configure: [zcl::attempt([zcl::read("genBasic", [attribute], #{ endpoint: 1 })], [zcl::warn(`Failed to read ${what} attribute: {error}`)])],
    };
    if has_get { settings.to_zigbee[0].convert_get = |key, meta| [zcl::read("genBasic", [attribute])]; }
    extend(settings)
}

// The double click scene names of dimmerS1DoubleClickScene / dimmerS2DoubleClickScene
fn double_click_scenes() { ["null", "on", "off", "dimming_up", "dimming_down", "dimming_to_brightest", "dimming_to_darkest"] }

// The extends of 81883 after dimmableLight() and electricityMeter()
fn dimmer_settings() {
    let modes = ["leading_edge_control", "trailing_edge_control"];
    let switch_modes = ["momentary_switch", "toggle_switch", "roller_blind_switch"];
    let toggles = ["disabled", "enabled"];
    [
        dimmer_setting("dimmer_load_control_mode", 0x7600, "uint8", modes,
            e::enum_("dimmer_load_control_mode", access::ALL, modes).with_label("Load Control Mode"), true, "dimmer load control mode"),
        dimmer_setting("dimmer_switch_mode", 0x7700, "uint8", switch_modes,
            e::enum_("dimmer_switch_mode", access::ALL, switch_modes).with_label("Switch Mode"), true, "dimmer switch mode"),
        dimmer_setting("dimmer_invert_switch", 0x7701, "boolean", toggles,
            e::enum_("dimmer_invert_switch", access::STATE_SET, toggles).with_label("Invert Switch"), false, "dimmer invert switch"),
        dimmer_setting("dimmer_scene_activation", 0x7702, "boolean", toggles,
            e::enum_("dimmer_scene_activation", access::STATE_SET, toggles).with_label("Scene Activation"), false, "dimmer scene activation"),
        dimmer_setting("dimmer_s1_double_click_scene", 0x7703, "uint8", double_click_scenes(),
            e::enum_("dimmer_s1_double_click_scene", access::STATE_SET, double_click_scenes()).with_label("S1 Double Click Scene"), false, "dimmer s1 double click scene"),
        dimmer_setting("dimmer_s2_double_click_scene", 0x7704, "uint8", double_click_scenes(),
            e::enum_("dimmer_s2_double_click_scene", access::STATE_SET, double_click_scenes()).with_label("S2 Double Click Scene"), false, "dimmer s2 double click scene"),
        dimmer_setting("dimmer_min_brightness_level", 0x7800, "uint8", (),
            e::numeric("dimmer_min_brightness_level", access::STATE_SET).with_value_min(1).with_value_max(100).with_value_step(1).with_label("Min Brightness Level"), false, "dimmer min brightness level"),
        dimmer_setting("dimmer_max_brightness_level", 0x7801, "uint8", (),
            e::numeric("dimmer_max_brightness_level", access::STATE_SET).with_value_min(1).with_value_max(100).with_value_step(1).with_label("Max Brightness Level"), false, "dimmer max brightness level"),
        dimmer_setting("dimmer_manual_dimming_step_size", 0x7802, "uint8", (),
            e::numeric("dimmer_manual_dimming_step_size", access::STATE_SET).with_value_min(1).with_value_max(25).with_value_step(1).with_label("Manual Dimming Step Size"), false, "dimmer manual dimming step size"),
        dimmer_setting("dimmer_manual_dimming_time", 0x7803, "uint16", (),
            e::numeric("dimmer_manual_dimming_time", access::STATE_SET).with_unit("ms").with_value_min(100).with_value_max(10000).with_value_step(100).with_label("Manual Dimming Time"), false, "dimmer manual dimming time"),
    ]
}
