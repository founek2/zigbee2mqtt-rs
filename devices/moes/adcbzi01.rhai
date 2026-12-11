// Moes ADCBZI01 — Curtain Robot
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ADCBZI01").

device(#{
    fingerprint: [
        #{ model_id: "TS030F", manufacturer_name: "_TZ3210_sxtfesc6" },
        #{ model_id: "TS030F", manufacturer_name: "_TZ3210_rundhkxp" },
    ],
    model: "ADCBZI01",
    vendor: "Moes",
    description: "Curtain Robot",

    exposes: [
        e::cover().with_position(),
        e::numeric("position", access::STATE).with_unit("%").with_description("Position"),
        e::battery(),
        e::illuminance(),
        e::enum_("work_state", access::STATE, ["standby", "opening", "closing"]).with_description("Current work state"),
        e::numeric("total_time", access::STATE).with_unit("s").with_description("Total operation time"),
        e::enum_("situation_set", access::STATE_SET, ["fully_open", "fully_close"]).with_description("Situation control"),
        e::enum_("fault", access::STATE, ["none"]).with_description("Fault status"),
        e::enum_("charging_status", access::STATE, ["none", "uncharged", "charging", "charged"]).with_description("Charging status"),
        e::numeric("open_threshold", access::STATE_SET).with_description("Light threshold for opening").with_value_min(0).with_value_max(100),
        e::numeric("close_threshold", access::STATE_SET).with_description("Light threshold for closing").with_value_min(0).with_value_max(100),
        e::numeric("curtain_status", access::STATE_SET).with_description("Curtain status").with_value_min(0).with_value_max(255),
        e::numeric("total_distance", access::STATE).with_unit("m").with_description("Total distance traveled"),
        e::numeric("factory_test", access::STATE).with_description("Factory test feedback").with_value_min(0).with_value_max(100),
        e::text("custom_week_prog_1", access::STATE_SET).with_description("Custom week program 1"),
        e::text("custom_week_prog_2", access::STATE_SET).with_description("Custom week program 2"),
        e::text("custom_week_prog_3", access::STATE_SET).with_description("Custom week program 3"),
        e::text("custom_week_prog_4", access::STATE_SET).with_description("Custom week program 4"),
        e::enum_("calibration", access::ALL, ["stop", "calibrate", "calibrate_reverse"]).with_description("Travel-range calibration. With the curtain fully closed, set 'calibrate' and the motor free-runs toward open; at the fully-open end set 'stop' to halt it and store the limit. Use 'calibrate_reverse' if it runs the wrong way. Always start fully closed, otherwise the open/close commands end up reversed."),
    ],

    from_zigbee: [fz::cover_position_tilt(), #{ cluster: "closuresWindowCovering", types: ["attributeReport", "readResponse"], convert: |msg, meta| { let v = msg.data.tuyaMotorReversal; if v != () { let name = switch v { 0 => "stop", 1 => "calibrate", 2 => "calibrate_reverse" }; #{ calibration: if name != () { name } else { js_string(v) } } } } }],
    to_zigbee: [tz::cover_position_tilt(), tz::cover_state(), #{ key: ["calibration"], convert_set: |key, value, meta| { let v = switch value { "stop" => 0, "calibrate" => 1, "calibrate_reverse" => 2 }; if v == () { throw `calibration: invalid value '${js_string(value)}'`; } #{ actions: [zcl::write("closuresWindowCovering", "tuyaMotorReversal", "enum8", v)], state: #{ calibration: value } } }, convert_get: |key, meta| [zcl::read("closuresWindowCovering", ["tuyaMotorReversal"])] }],

    extend: [
        custom_cluster("closuresWindowCovering", 258, #{ "tuyaMovingState": #{ id: 61440, type: 48 }, "tuyaCalibration": #{ id: 61441, type: 48 }, "tuyaMotorReversal": #{ id: 61442, type: 48 }, "moesCalibrationTime": #{ id: 61443, type: 33 }, "tuyaSwitchType": #{ id: 32768, type: 48 } }),
        tuya::datapoints([
            [1, "state", #{ lookup: #{ "open": 0, "stop": 1, "close": 2 } }],
            [2, "position", "coverPosition"],
            [3, "position", "coverPositionInverted"],
            [7, "work_state", #{ lookup: #{ "standby": 0, "opening": 1, "closing": 2 } }],
            [10, "total_time", "raw"],
            [11, "situation_set", #{ lookup: #{ "fully_open": 0, "fully_close": 1 } }],
            [12, "fault", #{ lookup: #{ "none": 0 } }],
            [13, "battery", "raw"],
            [101, "charging_status", #{ lookup: #{ "none": 0, "uncharged": 1, "charging": 2, "charged": 3 } }],
            [103, "custom_week_prog_1", "raw"],
            [104, "custom_week_prog_2", "raw"],
            [105, "custom_week_prog_3", "raw"],
            [106, "custom_week_prog_4", "raw"],
            [107, "illuminance", "raw"],
            [108, "open_threshold", "raw"],
            [109, "close_threshold", "raw"],
            [110, "curtain_status", "raw"],
            [111, "factory_test", "raw"],
            [112, "total_distance", "raw"],
        ]),
    ],

    configure: [
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
        zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 65000, 1, #{ endpoint: 1 }),
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
