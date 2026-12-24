// Ubisys J1 — Shutter control J1
// Port of the zigbee-herdsman-converters definition (src/devices/ubisys.ts, "J1").
// `configure_j1` logs the attributes it reads back as JSON with the keys sorted (herdsman: in
// the order of the response).

import "local";

device(#{
    zigbee_model: ["J1 (5502)", "J1-R (5602)"],
    model: "J1",
    vendor: "Ubisys",
    description: "Shutter control J1",
    ota: true,

    // the cover's features by the cached windowCoveringType (J1 technical reference, chapter
    // 7.2.5.1 Calibration)
    exposes: |device, options| {
        let cover = e::cover();
        let cover_type = if !is_dummy_device(device) {
            cluster_attribute_value(device.get_endpoint(1), "closuresWindowCovering", "windowCoveringType")
        } else {
            ()
        };
        cover = switch cover_type {
            // roller shade (one or two motors, exterior), drapery, awning, projector screen: lift only
            0 | 1 | 2 | 3 | 4 | 5 | 9 => cover.with_position(),
            // shutter, tilt blind: tilt only
            6 | 7 => cover.with_tilt(),
            _ => cover.with_position().with_tilt(),
        };
        [cover, e::power().with_access(access::STATE_GET), e::energy().with_access(access::STATE_GET)]
    },

    from_zigbee: [fz::cover_position_tilt(), fz::metering(), local::fz_configure_device_setup(), fz_operational_status()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt(), tz::metering_power(), tz_configure_j1(),
                local::tz_configure_device_setup(), tz::currentsummdelivered()],

    extend: [
        local::device_setup_cluster(),
        window_covering_cluster(),
        local::poll_current_summ_delivered(3),
        enum_lookup(#{ name: "motor_state", cluster: "closuresWindowCovering", attribute: "operationalStatus",
                       entity_category: "diagnostic",
                       description: "This attribute contains two bits which will be set while the motor is active. Thus, devices that do not support positioning or move at a slow pace can still provide feedback. Exposed as motor_state for compatibility.",
                       access: "STATE_GET", lookup: [["stopped", 0x00], ["opening", 0x01], ["closing", 0x02]] }),
        identify(),
    ],

    configure: local::configure_metering(3) + [
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
        zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 65000, 1, #{ endpoint: 1 }),
        zcl::report("closuresWindowCovering", "operationalStatus", 0, 65000, 0, #{ endpoint: 1 }),
    ],

    // The input's closuresWindowCovering is bound to endpoint 1 when factory fresh (technical
    // reference, section 7.3.4): record that binding
    on_event: local::default_bindings([[2, "closuresWindowCovering", 1]]),
});

// ubisysModernExtend.addCustomClusterClosuresWindowCovering(): writable versions of standard
// attributes, the calibration attributes and operationalStatus
fn window_covering_cluster() {
    let a = |id, type_| #{ id: id, type: type_, manufacturer_code: 0x10f2, write: true };
    let max = |id, type_, max| #{ id: id, type: type_, manufacturer_code: 0x10f2, write: true, max: max };
    custom_cluster("closuresWindowCovering", 0x0102, #{
        ubisysWindowCoveringType: a.call(0x0000, 0x30),
        ubisysConfigStatus: a.call(0x0007, 0x18),
        ubisysInstalledOpenLimitLiftCm: a.call(0x0010, 0x21),
        ubisysInstalledClosedLimitLiftCm: a.call(0x0011, 0x21),
        ubisysInstalledOpenLimitTiltDdegree: a.call(0x0012, 0x21),
        ubisysInstalledClosedLimitTiltDdegree: a.call(0x0013, 0x21),
        ubisysTurnaroundGuardTime: max.call(0x1000, 0x20, 0xff),
        ubisysLiftToTiltTransitionSteps: max.call(0x1001, 0x21, 0xffff),
        ubisysTotalSteps: max.call(0x1002, 0x21, 0xffff),
        ubisysLiftToTiltTransitionSteps2: max.call(0x1003, 0x21, 0xffff),
        ubisysTotalSteps2: max.call(0x1004, 0x21, 0xffff),
        ubisysAdditionalSteps: max.call(0x1005, 0x20, 0xff),
        ubisysInactivePowerThreshold: max.call(0x1006, 0x21, 0xffff),
        ubisysStartupSteps: max.call(0x1007, 0x21, 0xffff),
        operationalStatus: #{ id: 0x000a, type: 0x18 },
    })
}

// ubisys.fz.operational_status
fn fz_operational_status() {
    #{ cluster: "closuresWindowCovering", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           if msg.data.operationalStatus != () {
               #{ motor_state: get_from_lookup(msg.data.operationalStatus & 3, [[0, "stopped"], [1, "opening"], [2, "closing"]]) }
           }
       } }
}

// ubisys.tz.configure_j1
fn tz_configure_j1() {
    #{ key: ["configure_j1"],
       convert_set: |key, value, meta| {
           let steps_per_second = if js_truthy(value.steps_per_second) { value.steps_per_second } else { 50 };
           let calibrate = value.calibrate != ();
           // cancel any running calibration
           [zcl::read_then(zcl::read("closuresWindowCovering", ["windowCoveringMode"]),
               |values, meta| configure_j1(value, local::js_int(values.windowCoveringMode), steps_per_second, calibrate))]
       },
       convert_get: |key, meta| read_back() }
}

fn configure_j1(value, mode, steps_per_second, calibrate) {
    let cluster = "closuresWindowCovering";
    let calibration_bit = 0x02;
    let actions = [];
    if (mode & calibration_bit) != 0 {
        actions += [zcl::write(cluster, [["windowCoveringMode", mode & -3]]), zcl::wait(2000)];
    }
    // delay a bit if reconfiguring basic configuration attributes
    actions += write_from_json(value, "ubisysWindowCoveringType", (), (), 2);
    actions += write_from_json(value, "ubisysConfigStatus", (), (), 2);
    // herdsman means to take the mode written from here on, but its write returns nothing
    actions += write_from_json(value, "windowCoveringMode", (), (), 2);
    if calibrate {
        actions += [
            zcl::warn("ubisys: Cover calibration starting..."),
            // first of all, move to top position to not confuse calibration later
            zcl::warn("ubisys:   Moving cover to top position to get a good starting point..."),
            zcl::command(cluster, "upOpen", #{}),
        ];
        actions += wait_until_stopped();
        actions += [
            zcl::warn("ubisys:   Settings some attributes..."),
            // reset attributes
            zcl::write(cluster, [
                ["ubisysInstalledOpenLimitLiftCm", 0],
                ["ubisysInstalledClosedLimitLiftCm", 240],
                ["ubisysInstalledOpenLimitTiltDdegree", 0],
                ["ubisysInstalledClosedLimitTiltDdegree", 900],
                ["ubisysLiftToTiltTransitionSteps", 0xffff],
                ["ubisysTotalSteps", 0xffff],
                ["ubisysLiftToTiltTransitionSteps2", 0xffff],
                ["ubisysTotalSteps2", 0xffff],
            ], local::ubisys()),
            // enable calibration mode
            zcl::wait(2000),
            zcl::write(cluster, [["windowCoveringMode", mode | calibration_bit]]),
            zcl::wait(2000),
            // move down a bit and back up to detect upper limit
            zcl::warn("ubisys:   Moving cover down a bit..."),
            zcl::command(cluster, "downClose", #{}),
            zcl::wait(5000),
            zcl::command(cluster, "stop", #{}),
            zcl::wait(2000),
            zcl::warn("ubisys:   Moving up again to detect upper limit..."),
            zcl::command(cluster, "upOpen", #{}),
        ];
        actions += wait_until_stopped();
        actions += [zcl::warn("ubisys:   Moving down to count steps from open to closed..."), zcl::command(cluster, "downClose", #{})];
        actions += wait_until_stopped();
        actions += [zcl::warn("ubisys:   Moving up to count steps from closed to open..."), zcl::command(cluster, "upOpen", #{})];
        actions += wait_until_stopped();
    }
    // now write any attribute values present in JSON
    for attribute in ["ubisysInstalledOpenLimitLiftCm", "ubisysInstalledClosedLimitLiftCm",
                      "ubisysInstalledOpenLimitTiltDdegree", "ubisysInstalledClosedLimitTiltDdegree",
                      "ubisysTurnaroundGuardTime", "ubisysLiftToTiltTransitionSteps", "ubisysTotalSteps",
                      "ubisysLiftToTiltTransitionSteps2", "ubisysTotalSteps2", "ubisysAdditionalSteps",
                      "ubisysInactivePowerThreshold", "ubisysStartupSteps"] {
        actions += write_from_json(value, attribute, (), (), ());
    }
    // some convenience functions to not have to calculate
    let sps = steps_per_second;
    actions += write_from_json(value, "ubisysTotalSteps", "open_to_closed_s", |s| js_value(s * sps), ());
    actions += write_from_json(value, "ubisysTotalSteps2", "closed_to_open_s", |s| js_value(s * sps), ());
    actions += write_from_json(value, "ubisysLiftToTiltTransitionSteps", "lift_to_tilt_transition_ms", |s| js_value((s * sps).to_float() / 1000.0), ());
    actions += write_from_json(value, "ubisysLiftToTiltTransitionSteps2", "lift_to_tilt_transition_ms", |s| js_value((s * sps).to_float() / 1000.0), ());
    if calibrate {
        actions += [
            zcl::warn("ubisys:   Finalizing calibration..."),
            // disable calibration mode again
            zcl::wait(2000),
            zcl::write(cluster, [["windowCoveringMode", mode & -3]]),
            zcl::wait(2000),
            // re-read and dump all relevant attributes
            zcl::warn("ubisys:   Done - will now read back the results."),
        ];
        actions += read_back();
    }
    actions
}

// writeAttrFromJson(attr, jsonAttr, converterFunc, delaySecondsAfter): the value of the key
// (`ubisysTotalSteps` is `totalSteps`), written with the Ubisys manufacturer code
fn write_from_json(value, attribute, json_attribute, convert, delay) {
    let key = if json_attribute == () { attribute } else { json_attribute };
    if key.starts_with("ubisys") {
        key = key.sub_string(6, 1).to_lower() + key.sub_string(7);
    }
    let v = value[key];
    if v == () {
        return [];
    }
    if convert != () {
        v = convert.call(v);
    }
    let actions = [zcl::write("closuresWindowCovering", [[attribute, v]], local::ubisys())];
    if js_truthy(delay) {
        actions.push(zcl::wait(delay * 1000));
    }
    actions
}

// A float result as JavaScript's number: integral values are integers
fn js_value(v) {
    if type_of(v) == "f64" && v == v.floor() && v.abs() < 9007199254740992.0 { v.to_int() } else { v }
}

// waitUntilStopped(): every 2 s operationalStatus, until it is 0, then 2 s more
fn wait_until_stopped() {
    [
        zcl::wait(2000),
        zcl::read_then(zcl::read("closuresWindowCovering", ["operationalStatus"]),
            |values, meta| if values.operationalStatus != 0 { wait_until_stopped() } else { [zcl::wait(2000)] }),
    ]
}

// configure_j1's convertGet: reads and logs the configuration
fn read_back() {
    [
        log_read(["windowCoveringType", "physicalClosedLimitLiftCm", "physicalClosedLimitTiltDdegree",
                  "installedOpenLimitLiftCm", "installedClosedLimitLiftCm", "installedOpenLimitTiltDdegree",
                  "installedClosedLimitTiltDdegree"], #{}),
        log_read(["configStatus", "windowCoveringMode", "currentPositionLiftPercentage", "currentPositionLiftCm",
                  "currentPositionTiltPercentage", "currentPositionTiltDdegree", "operationalStatus"], #{}),
        log_read(["ubisysTurnaroundGuardTime", "ubisysLiftToTiltTransitionSteps", "ubisysTotalSteps",
                  "ubisysLiftToTiltTransitionSteps2", "ubisysTotalSteps2", "ubisysAdditionalSteps",
                  "ubisysInactivePowerThreshold", "ubisysStartupSteps"], local::ubisys()),
    ]
}

fn log_read(attributes, options) {
    zcl::read_then(zcl::read("closuresWindowCovering", attributes, options),
        |values, meta| [zcl::warn(`ubisys: Cover configuration read: ${json_stringify(values)}`)])
}
