// Zemismart ZM25RX-08/30 — Tubular motor
// Port of the zigbee-herdsman-converters definition (src/devices/zemismart.ts, "ZM25RX-08/30").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_7eue9vhc" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_bv1jcqqu" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_wehza30a" },
    ],
    model: "ZM25RX-08/30",
    vendor: "Zemismart",
    description: "Tubular motor",

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("motor_state", access::STATE, ["opening", "closing", "stopped"]).with_description("Current motor movement status").with_category("diagnostic"),
        e::battery(),
        e::enum_("program", access::SET, ["set_bottom", "set_upper", "reset"]).with_description("Set the upper/bottom limit"),
        e::enum_("click_control", access::SET, ["upper", "upper_micro", "lower", "lower_micro"]).with_description("Control motor in steps (ignores set limits; normal/micro = 120deg/5deg movement)"),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", #{ lookup: #{ "OPEN": tuya::enum_(0), "STOP": tuya::enum_(1), "CLOSE": tuya::enum_(2) }, when: [#{ option: "invert_cover", lookup: #{ "OPEN": tuya::enum_(2), "STOP": tuya::enum_(1), "CLOSE": tuya::enum_(0) } }] }],
            [2, "position", "coverPosition"],
            [3, "position", "coverPosition"],
            [5, "motor_direction", "tubularMotorDirection"],
            [7, "motor_state", #{ lookup: #{ "opening": tuya::enum_(0), "closing": tuya::enum_(1), "stopped": tuya::enum_(2) }, when: [#{ option: "invert_cover", lookup: #{ "opening": tuya::enum_(1), "closing": tuya::enum_(0), "stopped": tuya::enum_(2) } }] }],
            [13, "battery", "raw"],
            [101, "program", #{ lookup: #{ "set_bottom": tuya::enum_(1), "set_upper": tuya::enum_(0), "reset": tuya::enum_(4) }, when: [#{ option: "invert_cover", lookup: #{ "set_bottom": tuya::enum_(0), "set_upper": tuya::enum_(1), "reset": tuya::enum_(4) } }] }],
            [101, "click_control", #{ lookup: #{ "lower": tuya::enum_(3), "upper": tuya::enum_(2), "lower_micro": tuya::enum_(6), "upper_micro": tuya::enum_(5) }, when: [#{ option: "invert_cover", lookup: #{ "lower": tuya::enum_(2), "upper": tuya::enum_(3), "lower_micro": tuya::enum_(5), "upper_micro": tuya::enum_(6) } }] }],
            [103, "battery", "raw"],
        ]),
    ],
});
