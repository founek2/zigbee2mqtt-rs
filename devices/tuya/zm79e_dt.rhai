// Tervix ZM79E-DT — Pro Line Zigbee curtain motor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZM79E-DT").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ax8a8ahx" },
    ],
    model: "ZM79E-DT",
    vendor: "Tervix",
    description: "Pro Line Zigbee curtain motor",

    exposes: [
        e::text("work_state", access::STATE),
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("opening_mode", access::STATE_SET, ["tilt", "lift"]).with_description("Opening mode"),
        e::enum_("motor_direction", access::STATE_SET, ["left", "right"]).with_description("Motor side").with_category("config"),
        e::enum_("set_upper_limit", access::STATE_SET, ["start", "stop"]).with_description("Learning"),
        e::enum_("factory_reset", access::STATE_SET, ["SET"]).with_description("Remove limits"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", "coverPositionInverted"],
            [3, "position", "coverPositionInverted"],
            [4, "opening_mode", #{ lookup: #{ "tilt": tuya::enum_(0), "lift": tuya::enum_(1) } }],
            [7, "work_state", #{ lookup: #{ "standby": tuya::enum_(0), "success": tuya::enum_(1), "learning": tuya::enum_(2) } }],
            [101, "motor_direction", "motorDirectionSide"],
            [102, "set_upper_limit", #{ lookup: #{ "start": tuya::enum_(1), "stop": tuya::enum_(0) } }],
            [107, "factory_reset", "setLimit"],
        ]),
    ],
});
