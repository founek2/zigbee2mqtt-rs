// Bosch BMCT-SLZ — Light/shutter control unit II
// Port of the zigbee-herdsman-converters definition (src/devices/bosch.ts, "BMCT-SLZ"). Two
// switched outputs (left, right) or one shutter (endpoint 1), depending on `device_mode`; the
// exposes follow the mode and the switch type cached on endpoint 1.

import "general";
import "bmct";

const CLUSTER = "boschEnergyDevice";
const DEVICE_MODES = [["light", 0x04], ["shutter", 0x01], ["disabled", 0x00]];
const MOTOR_STATES = [["stopped", 0], ["opening", 1], ["closing", 2]];
const SWITCH_TYPES = [["button", 1], ["button_key_change", 2], ["rocker_switch", 3], ["rocker_switch_key_change", 4], ["none", 0]];
const SWITCH_MODES = [["coupled", 0], ["decoupled", 1], ["only_short_press_decoupled", 2], ["only_long_press_decoupled", 3]];
const OFF_ON = [["OFF", 0], ["ON", 1]];

// bmctCluster()
fn bmct_cluster() {
    custom_cluster("boschEnergyDevice", 0xfca0, #{
        deviceMode: general::attribute(0x0000, "enum8", 0xff),
        switchType: general::attribute(0x0001, "enum8", 0xff),
        switchMode: general::attribute(0x0031, "uint8", 0xff),
        calibrationOpeningTime: general::attribute(0x0002, "uint32", 0xffffffff),
        calibrationClosingTime: general::attribute(0x0003, "uint32", 0xffffffff),
        calibrationButtonHoldTime: general::attribute(0x0005, "uint8", 0xff),
        autoOffEnabled: general::attribute(0x0006, "bool", ()),
        autoOffTime: general::attribute(0x0007, "uint16", 0xffff),
        childLock: general::attribute(0x0008, "bool", ()),
        calibrationMotorStartDelay: general::attribute(0x000f, "uint8", 0xff),
        calibrationMotorReverseDirection: general::attribute(0x0032, "bool", ()),
        motorState: general::attribute(0x0013, "enum8", 0xff),
        unknownAttributeOne: general::attribute(0x0004, "bitmap8", ()),
        calibrationMotorEndPosition: general::attribute(0x0021, "uint8", 0xff),
        calibrationNewMotorStartDelay: general::attribute(0x0033, "uint16", 0xffff),
        slatRotationDurationOne: general::attribute(0x0010, "uint32", 0xffffffff),
        slatRotationDurationTwo: general::attribute(0x0011, "uint32", 0xffffffff),
        unknownAttributeTwo: general::attribute(0x002a, "bool", ()),
    }, #{ manufacturer_code: bosch::MANUFACTURER_CODE, commands: #{ startAutomaticMotorCalibration: #{ id: 0, parameters: [] } } })
}

fn is_rocker(switch_type) { switch_type == "rocker_switch" || switch_type == "rocker_switch_key_change" }

fn common_exposes(switch_type) {
    let exposes = [e::enum_("switch_type", access::ALL, general::keys(global::SWITCH_TYPES)).with_description("Module controlled by a rocker switch or a button")];
    if switch_type == "none" { return exposes; }
    let actions = if is_rocker(switch_type) {
        ["opened_left", "opened_right", "closed_left", "closed_right"]
    } else {
        ["press_released_left", "press_released_right", "hold_left", "hold_right", "hold_released_left", "hold_released_right"]
    };
    exposes + [e::action(actions), bmct::action_duration()]
}

fn switch_mode(modes) {
    e::enum_("switch_mode", access::ALL, modes)
        .with_description("Decouple the switch from the corresponding output to use it for other purposes. Please keep in mind that the available options depend on the used switch type.")
}

fn child_lock() {
    e::binary("child_lock", access::ALL, "ON", "OFF").with_description("Enable/Disable child lock")
}

fn light_exposes(endpoint, switch_type) {
    let exposes = [
        e::switch_().with_endpoint(endpoint),
        e::power_on_behavior().with_endpoint(endpoint),
        e::binary("auto_off_enabled", access::ALL, "ON", "OFF").with_endpoint(endpoint).with_description("Enable/Disable the automatic turn-off feature"),
        e::numeric("auto_off_time", access::ALL)
            .with_value_min(0).with_value_max(720).with_value_step(1).with_unit("min")
            .with_description("Turn off the output after the specified amount of time. Only in action when the automatic turn-off is enabled.")
            .with_endpoint(endpoint),
    ];
    if switch_type == "none" { return exposes; }
    let modes = if is_rocker(switch_type) { ["coupled", "decoupled"] } else { general::keys(global::SWITCH_MODES) };
    exposes + [switch_mode(modes).with_endpoint(endpoint), child_lock().with_endpoint(endpoint)]
}

fn cover_exposes(switch_type) {
    let exposes = [
        e::cover_position(),
        e::enum_("motor_state", access::STATE, general::keys(global::MOTOR_STATES)).with_description("Current shutter motor state"),
        seconds("calibration_closing_time", "Calibrate shutter closing time", 1, 90),
        seconds("calibration_opening_time", "Calibrate shutter opening time", 1, 90),
        seconds("calibration_button_hold_time", "Time to hold for long press", 0.1, 2),
        seconds("calibration_motor_start_delay", "Delay between command and motor start", 0, 20),
    ];
    if switch_type == "none" { return exposes; }
    let modes = if is_rocker(switch_type) { ["coupled"] } else { ["coupled", "only_long_press_decoupled"] };
    exposes + [switch_mode(modes), child_lock()]
}

fn seconds(name, description, min, max) {
    e::numeric(name, access::ALL).with_unit("s").with_description(description).with_value_min(min).with_value_max(max).with_value_step(0.1)
}

fn slz_exposes(device) {
    let mode_only = [e::enum_("device_mode", access::ALL, general::keys(global::DEVICE_MODES)).with_description("Device mode")];
    if is_dummy_device(device) { return mode_only; }
    let switch_type = get_key(global::SWITCH_TYPES, bmct::cached(device, "switchType"));
    switch get_key(global::DEVICE_MODES, bmct::cached(device, "deviceMode")) {
        "light" => common_exposes(switch_type) + light_exposes("left", switch_type) + light_exposes("right", switch_type),
        "shutter" => common_exposes(switch_type) + cover_exposes(switch_type),
        _ => mode_only,
    }
}

// Attributes of the module in state keys, `postfix`: per output
fn fz_slz() {
    #{ cluster: global::CLUSTER, types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let result = #{};
           let data = msg.data;
           let named = [
               ["device_mode", data.deviceMode, global::DEVICE_MODES, false],
               ["switch_type", data.switchType, global::SWITCH_TYPES, false],
               ["switch_mode", data.switchMode, global::SWITCH_MODES, true],
               ["motor_state", data.motorState, global::MOTOR_STATES + [["unknownOne", 3], ["unknownTwo", 4]], false],
           ];
           for entry in named {
               let name = get_key(entry[2], entry[1]);
               if name != () { result[if entry[3] { postfix_with_endpoint_name(entry[0], msg, meta) } else { entry[0] }] = name; }
           }
           if data.calibrationOpeningTime != () { result.calibration_opening_time = data.calibrationOpeningTime / 10.0; }
           if data.calibrationClosingTime != () { result.calibration_closing_time = data.calibrationClosingTime / 10.0; }
           if data.calibrationButtonHoldTime != () { result.calibration_button_hold_time = data.calibrationButtonHoldTime / 10.0; }
           if data.calibrationMotorStartDelay != () { result.calibration_motor_start_delay = data.calibrationMotorStartDelay / 10.0; }
           if data.childLock != () { result[postfix_with_endpoint_name("child_lock", msg, meta)] = if data.childLock == 1 { "ON" } else { "OFF" }; }
           if data.autoOffEnabled != () { result[postfix_with_endpoint_name("auto_off_enabled", msg, meta)] = if data.autoOffEnabled == 1 { "ON" } else { "OFF" }; }
           if data.autoOffTime != () { result[postfix_with_endpoint_name("auto_off_time", msg, meta)] = data.autoOffTime / 60.0; }
           result
       } }
}

// The state belongs to the shutter on endpoint 1, to the outputs on the others
fn is_shutter(meta) { !meta.is_group && meta.endpoint_name == () }

fn set_state(key, value, meta) {
    if is_shutter(meta) {
        return if key == "state" { tz::cover_state().convert_set(key, value, meta).actions } else { [] };
    }
    tz::on_off().convert_set(key, value, meta).actions
}

fn set_switch_type(value) {
    let actions = [
        zcl::write(global::CLUSTER, [["switchType", get_from_lookup(value, global::SWITCH_TYPES)]]),
        zcl::read(global::CLUSTER, ["switchType"]),
    ];
    for opts in [#{}, #{ endpoint: 2 }, #{ endpoint: 3 }] {
        actions.push(zcl::write(global::CLUSTER, [["switchMode", 0], ["childLock", 0]], opts));
        actions.push(zcl::read(global::CLUSTER, ["switchMode", "childLock"], opts));
    }
    actions
}

fn tz_slz() {
    let attributes = #{ device_mode: "deviceMode", switch_type: "switchType", switch_mode: "switchMode", child_lock: "childLock", auto_off_enabled: "autoOffEnabled", auto_off_time: "autoOffTime" };
    #{ key: ["device_mode", "switch_type", "switch_mode", "child_lock", "state", "on_time", "off_wait_time", "auto_off_enabled", "auto_off_time"],
       convert_set: |key, value, meta| {
           let write = |raw| zcl::write(global::CLUSTER, [[attributes[key], raw]]);
           let actions = switch key {
               "state" | "on_time" => return set_state(key, value, meta),
               "device_mode" => [write.call(get_from_lookup(value, global::DEVICE_MODES)), zcl::read(global::CLUSTER, ["deviceMode"])],
               "switch_type" => set_switch_type(value),
               "switch_mode" => [write.call(get_from_lookup(value, global::SWITCH_MODES))],
               "child_lock" | "auto_off_enabled" => [write.call(get_from_lookup(value, global::OFF_ON))],
               "auto_off_time" if is_number(value) => [write.call(value * 60)],
               _ => return [],
           };
           let state = #{};
           state[key] = value;
           #{ actions: actions, state: state }
       },
       convert_get: |key, meta| {
           if key in attributes { return zcl::read(global::CLUSTER, [attributes[key]]); }
           if is_shutter(meta) { [] } else { zcl::read("genOnOff", ["onOff"]) }
       } }
}

fn tz_calibration() {
    let attributes = #{ calibration_opening_time: "calibrationOpeningTime", calibration_closing_time: "calibrationClosingTime", calibration_button_hold_time: "calibrationButtonHoldTime", calibration_motor_start_delay: "calibrationMotorStartDelay" };
    #{ key: ["calibration_closing_time", "calibration_opening_time", "calibration_button_hold_time", "calibration_motor_start_delay"],
       convert_set: |key, value, meta| {
           let number = to_number(value, key);
           let state = #{};
           state[key] = number;
           #{ actions: [zcl::write(global::CLUSTER, [[attributes[key], number * 10]])], state: state }
       },
       convert_get: |key, meta| zcl::read(global::CLUSTER, [attributes[key]]) }
}

fn configure_output(id) {
    let ep = #{ endpoint: id };
    [
        zcl::bind("genIdentify", ep),
        zcl::bind("genOnOff", ep),
        zcl::bind(global::CLUSTER, ep),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, ep),
        zcl::read("genOnOff", ["onOff", "startUpOnOff"], ep),
        zcl::read(global::CLUSTER, ["switchMode", "childLock", "autoOffEnabled", "autoOffTime"], ep),
    ]
}

fn configure_shutter() {
    let ep = #{ endpoint: 1 };
    [
        zcl::bind("genIdentify", ep),
        zcl::bind("closuresWindowCovering", ep),
        zcl::bind(global::CLUSTER, ep),
        zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 65000, 1, ep),
        zcl::read("closuresWindowCovering", ["currentPositionLiftPercentage"], ep),
        zcl::report(global::CLUSTER, "motorState", 0, 65000, 0, ep),
        zcl::read(global::CLUSTER, ["switchType", "switchMode", "motorState", "calibrationOpeningTime", "calibrationClosingTime", "calibrationButtonHoldTime", "calibrationMotorStartDelay", "childLock"], ep),
    ]
}

device(#{
    zigbee_model: ["RBSH-MMS-ZB-EU"],
    model: "BMCT-SLZ",
    vendor: "Bosch",
    description: "Light/shutter control unit II",
    ota: true,

    exposes: |device, options| slz_exposes(device),

    extend: [
        device_endpoints(#{ endpoints: [["left", 2], ["right", 3]] }),
        electricity_meter(#{ voltage: false, current: false, power: #{ change: 1 }, energy: #{ change: 1 } }),
        bmct_cluster(),
        bosch::handle_renamed_custom_cluster("boschSpecific", "boschEnergyDevice"),
        bosch::handle_zcl_version_read_request(),
        extend(#{
            from_zigbee: [fz::on_off_force_multiendpoint(), fz::power_on_behavior(), fz::cover_position_tilt(), fz_slz(), bmct::fz_switch_action(true)],
            responders: [bmct::meta_changed("deviceMode"), bmct::meta_changed("switchType")],
            to_zigbee: [tz::power_on_behavior(), tz::cover_position_tilt(), tz_slz(), tz_calibration()],
        }),
        general::custom_metering_cluster(),
        general::reset_energy_meters(),
    ],

    configure: [zcl::read("boschEnergyDevice", ["deviceMode"], #{ endpoint: 1 }), zcl::bind("genIdentify", #{ endpoint: 1 }), zcl::read("boschEnergyDevice", ["switchType"], #{ endpoint: 1 })]
        + configure_output(2) + configure_output(3) + configure_shutter(),
});
