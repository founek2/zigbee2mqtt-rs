// Nova Digital EPJ-ZB — Smart sliding window pusher
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "EPJ-ZB").

device(#{
    zigbee_model: ["5rta89nj"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZ3210_emqmwtym" },
    ],
    model: "EPJ-ZB",
    vendor: "Nova Digital",
    description: "Smart sliding window pusher",

    exposes: [
        e::battery(),
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::binary("charge_state", access::STATE, "true", "false"),
        e::enum_("manual_mode", access::STATE_SET, ["Enable", "Disable"]),
        e::enum_("fault", access::STATE, ["Normal", "None", "Fault"]).with_description("Motor Fault"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Motor timeout").with_value_min(10).with_value_max(90),
        e::enum_("motor_direction", access::STATE_SET, ["left", "right"]).with_description("Motor side").with_category("config"),
        e::binary("slow_mode", access::STATE_SET, "ON", "OFF").with_description("Operate the motor slower and quieter than normal").with_category("config"),
        e::enum_("fixed_window_sash", access::STATE_SET, ["Up", "Down"]).with_description("Button position"),
        e::enum_("window_detection", access::STATE, ["Opened", "Closed", "Pending"]).with_description("Window detection status"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [4, "battery", "raw"],
            [102, "state", #{ lookup: #{ "OPEN": 0, "CLOSE": 1, "STOP": 2 } }],
            [104, "position", "coverPosition"],
            [105, "charge_state", "trueFalse1"],
            [106, "manual_mode", #{ lookup: #{ "Enable": 0, "Disable": 1 } }],
            [107, "fault", #{ lookup: #{ "Normal": 0, "None": 1, "Fault": 2 } }],
            [108, "countdown", "raw"],
            [109, "motor_direction", #{ lookup: #{ "left": 1, "right": 0 } }],
            [110, "slow_mode", "onOffEnumOn1"],
            [112, "fixed_window_sash", #{ lookup: #{ "Up": 1, "Down": 0 } }],
            [114, "window_detection", #{ lookup: #{ "Opened": 0, "Closed": 1, "Pending": 2 } }],
        ], #{ send_command: "sendData" }),
    ],
});
