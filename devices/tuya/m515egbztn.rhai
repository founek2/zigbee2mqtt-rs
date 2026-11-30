// Quoya M515EGBZTN — Zigbee roller blind
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "M515EGBZTN").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_gubdgai2" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_vdiuwbkq" },
    ],
    model: "M515EGBZTN",
    vendor: "Quoya",
    description: "Zigbee roller blind",

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
        e::enum_("cover_limit", access::STATE_SET, ["set_up", "set_down", "delete_up", "delete_down", "delete_both"]).with_description("Set current position as the limit position").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", "coverPositionInverted"],
            [5, "motor_direction", "tubularMotorDirection"],
            [16, "cover_limit", "coverLimit"],
        ]),
    ],
});
