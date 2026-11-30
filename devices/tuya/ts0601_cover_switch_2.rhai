// Tuya TS0601_cover_switch_2 — 2 gang switch and cover control touch panel with backlight and child lock
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_cover_switch_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_trwaxi57" },
    ],
    model: "TS0601_cover_switch_2",
    vendor: "Tuya",
    description: "2 gang switch and cover control touch panel with backlight and child lock",
    endpoints: #{ l1: 1, l2: 1 },
    multi_endpoint: true,

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::binary("backlight_mode", access::STATE_SET, "ON", "OFF").with_description("Backlight"),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
        e::enum_("calibration", access::STATE_SET, ["START", "END"]).with_description("Calibration"),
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
            [102, "child_lock", "onOff"],
            [107, "state_l2", "onOff"],
            [108, "state_l1", "onOff"],
        ]),
    ],
});
