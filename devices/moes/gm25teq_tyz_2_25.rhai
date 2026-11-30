// Moes GM25TEQ-TYZ-2/25 — Roller Shade Blinds Motor for 38mm Tube
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "GM25TEQ-TYZ-2/25").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_xtrnjaoz" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_xtrnjaoz" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_8whfphjv" },
    ],
    model: "GM25TEQ-TYZ-2/25",
    vendor: "Moes",
    description: "Roller Shade Blinds Motor for 38mm Tube",
    white_label: [
        #{ vendor: "Tuya", model: "GM35TEQ-TYZ-2/25", description: "Roller Shade Blinds Motor for 38mm Tube", fingerprint: [#{ manufacturer_name: "_TZE284_8whfphjv" }] },
    ],

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [9, "position", "coverPositionInverted"],
            [8, "position", "coverPositionInverted"],
            [11, "motor_direction", "tubularMotorDirection"],
        ]),
    ],
});
