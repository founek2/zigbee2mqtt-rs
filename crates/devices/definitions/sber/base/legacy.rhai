// The legacy converters of zigbee-herdsman-converters' src/devices/sber.ts (`sdevices.fz`,
// `sdevices.tz`) and the parts SBDV-00199 and SBDV-00200 share: their exposes and configure.

import "local";

fn bit(bitmap, mask) { (bitmap & mask) != 0 }

// sdevices.fz.emergency_shutoff_state
fn fz_emergency_shutoff_state() {
    #{ cluster: "manuSpecificSDevices", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let s = msg.data.emergencyShutoffState;
        if s == () { return (); }
        #{ emergency_overvoltage: bit(s, 0x01), emergency_undervoltage: bit(s, 0x02), emergency_overcurrent: bit(s, 0x04), emergency_overheat: bit(s, 0x08) }
    } }
}

// sdevices.fz.emergency_shutoff_state_v2
fn fz_emergency_shutoff_state_v2() {
    #{ cluster: "manuSpecificSDevices", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let s = msg.data.emergencyShutoffState;
        if s == () { return (); }
        #{ emergency_overcurrent: bit(s, 0x04), emergency_overheat: bit(s, 0x08), emergency_no_load: bit(s, 0x10) }
    } }
}

// sdevices.fz.led_indicator_settings
fn fz_led_indicator_settings() {
    #{ cluster: "manuSpecificSDevices", types: ["attributeReport", "readResponse"], convert: |msg, meta| local::led_state(msg, meta, true) }
}

// sdevices.fz.multistate_input (an unknown value is herdsman's `undefined` action)
fn fz_multistate_input() {
    #{ cluster: "genMultistateInput", types: ["attributeReport"], convert: |msg, meta| {
        let action = switch msg.data.presentValue { 0 => "hold", 1 => "single", 2 => "double", _ => "undefined" };
        #{ action: postfix_with_endpoint_name(action, msg, meta) }
    } }
}

// sdevices.fz.decouple_relay
fn fz_decouple_relay() {
    #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let state = #{};
        let v = msg.data.sdevicesRelayDecouple;
        if v != () {
            state[postfix_with_endpoint_name("relay_mode", msg, meta)] = get_from_lookup(v, [[0, "control_relay"], [1, "decoupled"]]);
        }
        state
    } }
}

// sdevices.fz.allow_double_click
fn fz_allow_double_click() {
    #{ cluster: "manuSpecificSDevices", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let result = #{};
        let v = msg.data.buttonEnableMultiClick;
        if v != () { result[postfix_with_endpoint_name("allow_double_click", msg, meta)] = on_off(v); }
        result
    } }
}

// sdevices.fz.cover_position_tilt (the definitions have no `meta.coverInverted`)
fn fz_cover_position_tilt() {
    #{ cluster: "closuresWindowCovering", types: ["attributeReport", "readResponse"], options: [e::invert_cover()], convert: |msg, meta| {
        let result = #{};
        let invert = js_truthy(meta.options.invert_cover);
        let value = msg.data.currentPositionLiftPercentage;
        if value != () && value <= 100 {
            result[postfix_with_endpoint_name("position", msg, meta)] = if invert { value } else { 100 - value };
            result[postfix_with_endpoint_name("current_state", msg, meta)] = if value == 100 { "CLOSE" } else { "OPEN" };
        }
        let mode = msg.data.windowCoveringMode;
        if mode != () {
            result[postfix_with_endpoint_name("cover_mode", msg, meta)] = #{ reversed_cover: bit(mode, 1) };
        }
        result
    } }
}

// sdevices.fz.closures
fn fz_closures() {
    #{ cluster: "closuresWindowCovering", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let result = #{};
        if msg.data.sdevicesCalibrationTime != () {
            result[postfix_with_endpoint_name("calibration_time", msg, meta)] = msg.data.sdevicesCalibrationTime * 0.1;
        }
        if msg.data.sdevicesMotorTimeout != () {
            result[postfix_with_endpoint_name("motor_timeout", msg, meta)] = msg.data.sdevicesMotorTimeout;
        }
        result
    } }
}

// sdevices.fz.sensor_error
fn fz_sensor_error() {
    #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let s = msg.data.sdevicesSensorError;
        if s == () { return (); }
        #{ sensor_error_remote_disconnected: bit(s, 0x01), sensor_error_local_disconnected: bit(s, 0x02), sensor_error_short_circuit: bit(s, 0x04) }
    } }
}

// sdevices.fz.event_status
fn fz_event_status() {
    #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let s = msg.data.sdevicesEventStatus;
        if s == () { return (); }
        #{ status_heat_inefficient: bit(s, 0x01), status_antifrost: bit(s, 0x02), status_invalid_time: bit(s, 0x08) }
    } }
}

// utils.determineEndpoint(entity, meta, "manuSpecificSDevices"): without an endpoint in the
// request, the first endpoint with the cluster
fn on_sdevices_endpoint(meta, actions) {
    if meta.endpoint_name == () { [zcl::on_first_endpoint_with("manuSpecificSDevices", actions)] } else { actions }
}

// sdevices.tz.custom_on_off
fn tz_custom_on_off() {
    #{ key: ["state"],
       convert_set: |key, value, meta| {
           let state = if type_of(meta.message.state) == "string" { meta.message.state.to_lower() } else { () };
           validate_value(state, ["toggle", "off", "on"]);
           let actions = [zcl::command("genOnOff", state, #{})];
           if state == "toggle" {
               let current = meta.state[if meta.endpoint_name == () { "state" } else { `state_${meta.endpoint_name}` }];
               return #{ actions: actions, state: if js_truthy(current) { #{ state: if current == "OFF" { "ON" } else { "OFF" } } } else { #{} } };
           }
           #{ actions: actions, state: #{ state: state.to_upper() } }
       },
       // Read only for an explicit endpoint: endpoint 3 (the cover) has no genOnOff
       convert_get: |key, meta| if meta.endpoint_name != () { [zcl::read("genOnOff", ["onOff"])] } else { [] } }
}

// sdevices.tz.led_indicator_on_settings / led_indicator_off_settings
fn tz_led_indicator_settings(which) {
    #{ key: local::led_keys(which),
       convert_set: |key, value, meta| #{
           actions: on_sdevices_endpoint(meta, [zcl::write("manuSpecificSDevices", local::led_payload(key, value), local::default_response())]),
           state: local::keyed(key, value),
       },
       convert_get: |key, meta| on_sdevices_endpoint(meta, [zcl::read("manuSpecificSDevices", local::led_attributes(which), local::default_response())]) }
}

// sdevices.tz.identify
fn tz_identify() {
    #{ key: ["identify"],
       options: [e::numeric("identify_timeout", access::SET)
           .with_description("Sets the duration of the identification procedure in seconds (i.e., how long the device would flash)." +
               "The value ranges from 1 to 60 seconds (default: 30).")
           .with_value_min(1).with_value_max(60)],
       convert_set: |key, value, meta| [zcl::command("genIdentify", "identify", #{ identifytime: meta.options.identify_timeout ?? 30 })] }
}

// sdevices.tz.decouple_relay
fn tz_decouple_relay() {
    #{ key: ["relay_mode"],
       convert_set: |key, value, meta| {
           if type_of(value) != "string" { return (); }
           #{ actions: [zcl::write("genOnOff", [["sdevicesRelayDecouple", get_from_lookup(value, [["control_relay", 0], ["decoupled", 1]])]], local::sdevices())],
              state: #{ relay_mode: value.to_lower() } }
       },
       convert_get: |key, meta| [zcl::read("genOnOff", ["sdevicesRelayDecouple"], local::sdevices())] }
}

// sdevices.tz.allow_double_click
fn tz_allow_double_click() {
    #{ key: ["allow_double_click"],
       convert_set: |key, value, meta| {
           if type_of(value) != "string" { return (); }
           #{ actions: on_sdevices_endpoint(meta, [zcl::write("manuSpecificSDevices", [["buttonEnableMultiClick", if value.to_upper() == "ON" { 1 } else { 0 }]], local::default_response())]),
              state: local::keyed(key, value) }
       },
       convert_get: |key, meta| on_sdevices_endpoint(meta, [zcl::read("manuSpecificSDevices", ["buttonEnableMultiClick"], local::default_response())]) }
}

// sdevices.tz.cover_mode: herdsman merges the value into the cover's `cover_mode` state (an
// error without one) and writes only `reversed_cover` of it (`old_value |` an object is 0)
fn tz_cover_mode() {
    #{ key: ["cover_mode"],
       convert_set: |key, value, meta| {
           assert_object(value, key);
           let combined = meta.state.cover_mode_cover;
           if combined == () { throw "Cannot convert undefined or null to object"; }
           combined += value;
           #{ actions: [zcl::write("closuresWindowCovering", [["windowCoveringMode", if js_truthy(combined.reversed_cover) { 1 } else { 0 }]])],
              state: #{ cover_mode: combined } }
       },
       convert_get: |key, meta| [zcl::read("closuresWindowCovering", ["windowCoveringMode"])] }
}

// sdevices.tz.cover_state
fn tz_cover_state() {
    #{ key: ["current_state"],
       convert_set: |key, value, meta| {
           assert_string(value, key);
           [zcl::command("closuresWindowCovering", get_from_lookup(value.to_lower(),
               [["open", "upOpen"], ["close", "downClose"], ["stop", "stop"], ["on", "upOpen"], ["off", "downClose"]]), #{})]
       } }
}

// sdevices.tz.closures_custom
fn tz_closures_custom() {
    #{ key: ["calibration_time", "motor_timeout"],
       convert_set: |key, value, meta| {
           assert_number(value);
           if key == "calibration_time" {
               return #{ actions: [zcl::write("closuresWindowCovering", [["sdevicesCalibrationTime", value * 10]], local::sdevices())], state: #{ calibration_time: value } };
           }
           #{ actions: [zcl::write("closuresWindowCovering", [["sdevicesMotorTimeout", value]], local::sdevices())], state: #{ motor_timeout: value } }
       },
       convert_get: |key, meta| [zcl::read("closuresWindowCovering", [if key == "calibration_time" { "sdevicesCalibrationTime" } else { "sdevicesMotorTimeout" }], local::sdevices())] }
}

// sdevices.tz.thermostat_abs_min_heat_setpoint_limit / thermostat_abs_max_heat_setpoint_limit
fn tz_abs_heat_setpoint_limit(key, attribute) {
    #{ key: [key], convert_get: |key, meta| [zcl::read("hvacThermostat", [attribute])] }
}

// ---- SBDV-00199 / SBDV-00200 ----

fn switch_cover_from_zigbee() {
    [fz::on_off(), fz::power_on_behavior(), fz_cover_position_tilt(), fz_multistate_input(), fz_led_indicator_settings(), fz_decouple_relay(),
     fz_allow_double_click(), fz_closures()]
}

fn switch_cover_to_zigbee() {
    [tz_custom_on_off(), tz::power_on_behavior(), tz::cover_position_tilt(), tz_cover_state(), tz_cover_mode(), tz_identify(),
     tz_led_indicator_settings("on"), tz_led_indicator_settings("off"), tz_decouple_relay(), tz_allow_double_click(), tz_closures_custom()]
}

// The cover mode's exposes, `state_name` the name of its state expose ("State" on SBDV-00199)
fn cover_exposes(state_name) {
    let ep = "cover";
    [
        e::enum_(state_name, access::STATE_SET, ["OPEN", "CLOSE", "STOP"]).with_property("current_state").with_endpoint(ep),
        e::numeric("position", access::ALL).with_value_min(0).with_value_max(100)
            .with_description("Position of this cover, 100 is fully open if 'Invert cover' option is false (default)").with_unit("%").with_endpoint(ep),
        e::composite("cover_mode", "cover_mode", access::ALL)
            .with_feature(e::binary("reversed", access::ALL, true, false).with_description("Reversal of the motor rotating direction")).with_endpoint(ep),
        e::numeric("calibration_time", access::ALL).with_value_min(0).with_value_max(3600).with_value_step(0.1).with_description("Calibration time")
            .with_unit("s").with_endpoint(ep),
        e::numeric("motor_timeout", access::ALL).with_value_min(0).with_value_max(3600).with_description("Timeout for continuous motor action")
            .with_unit("s").with_endpoint(ep),
        e::enum_("identify", access::SET, ["identify"]).with_label("Identify").with_description("Initiate device identification")
            .with_category("config").with_endpoint(ep),
        e::binary("led_indicator_off_enable", access::ALL, "ON", "OFF").with_label("LED indication").with_description("Is LED indicator enabled")
            .with_endpoint(ep),
        e::numeric("led_indicator_off_h", access::ALL).with_unit("°").with_value_min(0).with_value_max(359).with_label("Hue")
            .with_description("Hue of LED indicator").with_endpoint(ep),
        e::numeric("led_indicator_off_s", access::ALL).with_value_min(0).with_value_max(0xfe).with_label("Saturation")
            .with_description("Saturation of LED indicator").with_endpoint(ep),
        e::numeric("led_indicator_off_b", access::ALL).with_value_min(1).with_value_max(0xfe).with_label("Brightness")
            .with_description("Brightness of LED indicator").with_endpoint(ep),
    ]
}

// The two-button switch mode's exposes
fn switch_exposes() {
    let exposes = [e::action(["hold_switch_1", "hold_switch_2", "single_switch_1", "single_switch_2", "double_switch_1", "double_switch_2"])];
    for i in 1..=2 {
        let ep = `switch_${i}`;
        let prefix = `(${i}) `;
        exposes += [
            e::switch_().with_endpoint(ep),
            e::power_on_behavior(["off", "on", "toggle", "previous"]).with_label(`${prefix}Power-on behavior`).with_endpoint(ep),
            e::enum_("relay_mode", access::ALL, ["control_relay", "decoupled"]).with_label(`${prefix}Relay mode`).with_description("Decoupled mode")
                .with_endpoint(ep),
            e::binary("allow_double_click", access::ALL, "ON", "OFF").with_label(`${prefix}Allow double clicks`)
                .with_description("Allow detection of double clicks, may introduce delay in reaction when enabled").with_endpoint(ep),
            e::enum_("identify", access::SET, ["identify"]).with_label(`${prefix}Identify`).with_description("Initiate device identification")
                .with_category("config").with_endpoint(ep),
        ];
        exposes += (local::led_exposes("on", prefix, "ON state") + local::led_exposes("off", prefix, "OFF state")).map(|x| x.with_endpoint(ep));
    }
    exposes
}

// The childLock read, with UNSUPPORTED_ATTRIBUTE ignored when `guarded` (SBDV-00199)
fn child_lock_read(endpoint, guarded) {
    let read = zcl::read("manuSpecificSDevices", ["childLock"], #{ endpoint: endpoint });
    if guarded { local::read_if_supported("manuSpecificSDevices", ["childLock"], #{ endpoint: endpoint }) } else { read }
}

// The configure of the cover mode or the switch mode
fn switch_cover_mode_configure(cover, guarded) {
    let sd = local::sdevices();
    if cover {
        let ep3 = #{ endpoint: 3 };
        return [
            zcl::read("genBasic", ["serialNumber"], ep3),
            zcl::read("closuresWindowCovering", ["currentPositionLiftPercentage", "windowCoveringMode"], ep3),
            zcl::read("closuresWindowCovering", ["sdevicesCalibrationTime", "sdevicesMotorTimeout"], sd + ep3),
            zcl::read("manuSpecificSDevices", ["ledIndicatorOffEnable", "ledIndicatorOffH", "ledIndicatorOffS", "ledIndicatorOffB"], sd + ep3),
            zcl::bind("closuresWindowCovering", ep3),
            zcl::bind("manuSpecificSDevices", ep3),
            zcl::bind("haDiagnostic", ep3),
            child_lock_read(3, guarded),
        ];
    }
    let leds = ["buttonEnableMultiClick", "ledIndicatorOnEnable", "ledIndicatorOnH", "ledIndicatorOnS", "ledIndicatorOnB",
        "ledIndicatorOffEnable", "ledIndicatorOffH", "ledIndicatorOffS", "ledIndicatorOffB"];
    [
        zcl::read("genBasic", ["serialNumber"], #{ endpoint: 1 }),
        zcl::read("genOnOff", ["onOff", "startUpOnOff"], #{ endpoint: 1 }),
        zcl::read("genOnOff", ["onOff", "startUpOnOff"], #{ endpoint: 2 }),
        zcl::read("genOnOff", ["sdevicesRelayDecouple"], sd + #{ endpoint: 1 }),
        zcl::read("genOnOff", ["sdevicesRelayDecouple"], sd + #{ endpoint: 2 }),
        zcl::read("manuSpecificSDevices", leds, sd + #{ endpoint: 1 }),
        zcl::read("manuSpecificSDevices", leds, sd + #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genMultistateInput", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genMultistateInput", #{ endpoint: 2 }),
        zcl::bind("manuSpecificSDevices", #{ endpoint: 1 }),
        zcl::bind("haDiagnostic", #{ endpoint: 1 }),
        child_lock_read(1, guarded),
    ]
}

// SBDV-00199 / SBDV-00200 configure: endpoint 3's genBasic deviceEnabled says whether the
// device is in cover mode (`device.meta.window_covering_enabled`, false without endpoint 3 or
// when the attribute is unsupported; another failure fails the configure)
fn switch_cover_configure(guarded) {
    [zcl::computed(|meta| {
        if meta.device.get_endpoint(3) == () {
            return [zcl::set_device_meta("window_covering_enabled", false)] + switch_cover_mode_configure(false, guarded);
        }
        [zcl::read_then(zcl::read("genBasic", ["deviceEnabled"], #{ endpoint: 3 }), |values, meta| {
            let cover = false;
            if meta.error != () {
                if !meta.error.contains("UNSUPPORTED_ATTRIBUTE") { return [zcl::fail(meta.error)]; }
            } else {
                cover = js_truthy(values.deviceEnabled);
            }
            [zcl::set_device_meta("window_covering_enabled", cover)] + switch_cover_mode_configure(cover, guarded)
        }, #{ on_failure: "continue" })]
    })]
}
