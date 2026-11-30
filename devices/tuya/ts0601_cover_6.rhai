// Tuya TS0601_cover_6 — Cover motor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_cover_6").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_cpbo62rn" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_libht6ua" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_libht6ua" },
    ],
    model: "TS0601_cover_6",
    vendor: "Tuya",
    description: "Cover motor",
    white_label: [
        #{ vendor: "Tuya", model: "LY-108", description: "Cover", fingerprint: [#{ manufacturer_name: "_TZE200_cpbo62rn" }] },
    ],

    exposes: [
        e::text("work_state", access::STATE),
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::battery(),
        e::numeric("illuminance", access::STATE).with_unit("%").with_description("Measured illuminance"),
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
            [13, "battery", "raw"],
            [101, "motor_direction", "motorDirectionSide"],
            [102, "set_upper_limit", #{ lookup: #{ "start": tuya::enum_(1), "stop": tuya::enum_(0) } }],
            [104, "illuminance", "raw"],
            [107, "factory_reset", "setLimit"],
        ]),
    ],
});
