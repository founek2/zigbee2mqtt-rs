// Tuya TS0601_cover_8 — Cover motor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_cover_8").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_r0jdjrvi" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_g5xqosu7" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_g5xqosu7" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_fzo2pocs" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_fzo2pocs" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_9vpe3fl1" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_alh14edn" },
    ],
    model: "TS0601_cover_8",
    vendor: "Tuya",
    description: "Cover motor",
    white_label: [
        #{ vendor: "Lilistore", model: "TS0601_lilistore", description: "Cover motor", fingerprint: [#{ manufacturer_name: "_TZE204_r0jdjrvi" }] },
        #{ vendor: "Zemismart", model: "ZM90E-DT250N/A400", description: "Window opener", fingerprint: [#{ manufacturer_name: "_TZE204_r0jdjrvi" }] },
        #{ vendor: "Nova Digital", model: "CMR-1", description: "Roller Blind Motor", fingerprint: [#{ manufacturer_name: "_TZE200_9vpe3fl1" }] },
        #{ vendor: "Tuya", model: "TS0601_alh14edn", description: "Smart Blinds Controller", fingerprint: [#{ manufacturer_name: "_TZE28C1000000_alh14edn" }] },
        #{ vendor: "Zemismart", model: "ZM25TQ", description: "Tubular motor", fingerprint: [#{ manufacturer_name: "_TZE200_fzo2pocs" }] },
    ],

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: |device, options| {
        let exposes = [
            e::cover().with_position().set_access("position", access::STATE_SET),
            e::enum_("reverse_direction", access::STATE_SET, ["forward", "back"]).with_description("Reverse the motor direction"),
        ];
        if is_dummy_device(device) || device.manufacturer_name in ["_TZE200_9vpe3fl1", "_TZE200_fzo2pocs", "_TZE200_g5xqosu7", "_TZE204_g5xqosu7", "_TZE204_r0jdjrvi", "_TZE284_fzo2pocs"] {
            exposes += [
                e::binary("motor_fault", access::STATE, true, false).with_description("Motor Fault"),
                e::enum_("upper_stroke_limit", access::STATE_SET, ["SET", "RESET"]).with_description("Set or Reset the upper stroke limit").with_category("config"),
                e::enum_("middle_stroke_limit", access::STATE_SET, ["SET", "RESET"]).with_description("Set or Reset the middle stroke limit").with_category("config"),
                e::enum_("lower_stroke_limit", access::STATE_SET, ["SET", "RESET"]).with_description("Set or Reset the lower stroke limit").with_category("config"),
                e::enum_("motor_working_mode", access::STATE_SET, ["continuous", "intermittently"]).with_description("Motor operating mode").with_category("config"),
            ];
        }
        exposes
    },

    extend: [
        force_power_source("Mains (single phase)"),
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", "coverPositionInverted"],
            [3, "position", "coverPositionInverted"],
            [5, "reverse_direction", #{ lookup: #{ "forward": tuya::enum_(0), "back": tuya::enum_(1) } }],
            [12, "motor_fault", "trueFalse1"],
            [103, "upper_stroke_limit", #{ lookup: #{ "SET": true, "RESET": false } }],
            [104, "middle_stroke_limit", #{ lookup: #{ "SET": true, "RESET": false } }],
            [105, "lower_stroke_limit", #{ lookup: #{ "SET": true, "RESET": false } }],
            [106, "motor_working_mode", #{ lookup: #{ "continuous": tuya::enum_(0), "intermittently": tuya::enum_(1) } }],
        ]),
    ],
});
