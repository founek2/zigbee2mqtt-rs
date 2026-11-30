// Manhot MB60L-ZG-ZT-TY — Smart blinds motor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "MB60L-ZG-ZT-TY").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_2gi1hy8s" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_2gi1hy8s" },
    ],
    model: "MB60L-ZG-ZT-TY",
    vendor: "Manhot",
    description: "Smart blinds motor",

    exposes: [
        e::battery(),
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("set_limits", access::STATE_SET, ["up", "down", "reset"]),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
        e::binary("tilt_mode", access::STATE_SET, "ON", "OFF").with_description("Step movement"),
        e::binary("child_lock", access::STATE_SET, "ON", "OFF").with_description("Child Lock"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [9, "position", "coverPositionInverted"],
            [11, "motor_direction", "tubularMotorDirection"],
            [13, "battery", "raw"],
            [16, "set_limits", #{ lookup: #{ "up": tuya::enum_(0), "down": tuya::enum_(1), "reset": tuya::enum_(2) } }],
            [101, "child_lock", "onOff"],
            [103, "tilt_mode", "onOff"],
        ]),
    ],
});
