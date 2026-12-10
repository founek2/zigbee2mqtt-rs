// Tuya _TZE204_q9xty0ad — Ayvolt Blinds
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "_TZE204_q9xty0ad").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_q9xty0ad" },
    ],
    model: "_TZE204_q9xty0ad",
    vendor: "Tuya",
    description: "Ayvolt Blinds",

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("motor_state", access::STATE, ["opening", "closing", "stopped"]).with_description("Current motor movement status").with_category("diagnostic"),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", #{ lookup: #{ "OPEN": tuya::enum_(0), "STOP": tuya::enum_(1), "CLOSE": tuya::enum_(2) }, when: [#{ option: "invert_cover", lookup: #{ "OPEN": tuya::enum_(2), "STOP": tuya::enum_(1), "CLOSE": tuya::enum_(0) } }] }],
            [3, "motor_state", #{ lookup: #{ "opening": tuya::enum_(0), "closing": tuya::enum_(1) }, when: [#{ option: "invert_cover", lookup: #{ "opening": tuya::enum_(1), "closing": tuya::enum_(0) } }] }],
            [8, (), #{ from: "coverPosition", result_key: "position" }],
            [9, "position", "coverPosition"],
            [11, "motor_direction", "tubularMotorDirection"],
        ]),
    ],
});
