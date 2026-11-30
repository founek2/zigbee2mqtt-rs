// Tuya TS0601_cover_with_2_switch — Curtain/blind switch with 2 Gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_cover_with_2_switch").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_5nldle7w" },
    ],
    model: "TS0601_cover_with_2_switch",
    vendor: "Tuya",
    description: "Curtain/blind switch with 2 Gang switch",
    white_label: [
        #{ vendor: "Homeetec", model: "37022173", description: "Curtain/blind switch with 2 Gang switch", fingerprint: [#{ manufacturer_name: "_TZE200_5nldle7w" }] },
    ],
    endpoints: #{ l1: 1, l2: 1 },
    multi_endpoint: true,

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::enum_("calibration", access::STATE_SET, ["START", "END"]).with_description("Calibration"),
        e::binary("backlight_mode", access::STATE_SET, "ON", "OFF").with_description("Backlight"),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
        e::binary("child_lock", access::STATE_SET, "ON", "OFF").with_description("Child Lock"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", "coverPosition"],
            [3, "calibration", #{ lookup: #{ "START": tuya::enum_(0), "END": tuya::enum_(1) } }],
            [7, "backlight_mode", "onOff"],
            [8, "motor_direction", "tubularMotorDirection"],
            [101, "state_l2", "onOff"],
            [102, "state_l1", "onOff"],
            [103, "child_lock", "onOff"],
        ]),
    ],
});
