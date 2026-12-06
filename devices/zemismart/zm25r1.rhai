// Zemismart ZM25R1 — Tubular motor
// Port of the zigbee-herdsman-converters definition (src/devices/zemismart.ts, "ZM25R1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_1vxgqfba" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_wdfurkoa" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_sq6affpe" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_wdfurkoa" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_6fopvb6v" },
    ],
    model: "ZM25R1",
    vendor: "Zemismart",
    description: "Tubular motor",
    white_label: [
        #{ vendor: "Zemismart", model: "ZM25R3", description: "Tubular motor", fingerprint: [#{ manufacturer_name: "_TZE200_sq6affpe" }] },
    ],

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
        e::enum_("motor_working_mode", access::STATE_SET, ["continuous", "intermittently"]).with_description("Motor operating mode").with_category("config"),
        e::enum_("remote_pair", access::STATE_SET, ["on", "off"]).with_description("Remote control pairing mode").with_category("config"),
        e::enum_("upper_stroke_limit", access::STATE_SET, ["SET", "RESET"]).with_description("Set / Reset the upper stroke limit").with_category("config"),
        e::enum_("middle_stroke_limit", access::STATE_SET, ["SET", "RESET"]).with_description("Set / Reset the middle stroke limit").with_category("config"),
        e::enum_("lower_stroke_limit", access::STATE_SET, ["SET", "RESET"]).with_description("Set / Reset the lower stroke limit").with_category("config"),
    ],

    from_zigbee: [tuya::fz_legacy_cover()],
    to_zigbee: [tuya::tz_legacy_cover_control()],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [5, "motor_direction", "tubularMotorDirection"],
            [101, "remote_pair", #{ lookup: #{ "on": true, "off": false } }],
            [103, "upper_stroke_limit", #{ lookup: #{ "SET": true, "RESET": false } }],
            [104, "middle_stroke_limit", #{ lookup: #{ "SET": true, "RESET": false } }],
            [105, "lower_stroke_limit", #{ lookup: #{ "SET": true, "RESET": false } }],
            [106, "motor_working_mode", #{ lookup: #{ "continuous": tuya::enum_(0), "intermittently": tuya::enum_(1) } }],
        ]),
    ],
});
