// Zemismart ZMP1 — Blind driver
// Port of the zigbee-herdsman-converters definition (src/devices/zemismart.ts, "ZMP1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_6hrnp30w" },
    ],
    model: "ZMP1",
    vendor: "Zemismart",
    description: "Blind driver",

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("motor_state", access::STATE, ["opening", "closing", "stopped"]).with_description("Current motor movement status").with_category("diagnostic"),
        e::battery(),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", #{ lookup: #{ "OPEN": tuya::enum_(0), "STOP": tuya::enum_(1), "CLOSE": tuya::enum_(2) }, when: [#{ option: "invert_cover", lookup: #{ "OPEN": tuya::enum_(2), "STOP": tuya::enum_(1), "CLOSE": tuya::enum_(0) } }] }],
            [2, "position", "coverPosition"],
            [3, "position", "coverPosition"],
            [5, "motor_direction", "tubularMotorDirection"],
            [7, "motor_state", #{ lookup: #{ "opening": tuya::enum_(0), "closing": tuya::enum_(1) }, when: [#{ option: "invert_cover", lookup: #{ "opening": tuya::enum_(1), "closing": tuya::enum_(0) } }] }],
            [13, "battery", "raw"],
        ]),
    ],
});
