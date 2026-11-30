// Tuya TS0601_cover_11 — Cover motor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_cover_11").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_r3szw0xr" },
    ],
    model: "TS0601_cover_11",
    vendor: "Tuya",
    description: "Cover motor",

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("dot_mode", access::STATE_SET, ["single", "multi"]).with_description("Dot mode"),
        e::enum_("direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor direction"),
        e::enum_("cover_limit", access::STATE_SET, ["set_up", "set_down", "delete_up", "delete_down", "delete_both"]).with_description("Set current position as the limit position").with_category("config"),
        e::numeric("speed", access::STATE_SET).with_description("Motor speed").with_value_min(1).with_value_max(5),
        e::enum_("motor_state", access::STATE, ["opening", "closing", "stopped"]).with_description("Current motor movement status").with_category("diagnostic"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [3, "motor_state", "motorState"],
            [9, "position", "coverPositionInverted"],
            [8, "position", "coverPositionInverted"],
            [103, "speed", "raw"],
            [104, "dot_mode", #{ lookup: #{ "single": tuya::enum_(0), "multi": tuya::enum_(1) } }],
            [11, "direction", #{ lookup: #{ "normal": tuya::enum_(0), "reversed": tuya::enum_(1) } }],
            [16, "cover_limit", "coverLimit"],
        ]),
    ],
});
