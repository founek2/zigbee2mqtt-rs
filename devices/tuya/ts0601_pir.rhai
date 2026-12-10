// Tuya TS0601_pir — Haozee PIR sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_pir").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_f1pvdgoh" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_me6wtiqs" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ghynnvos" },
        #{ model_id: "\u0000B", manufacturer_name: "_TZE200_f1pvdgoh" },
    ],
    model: "TS0601_pir",
    vendor: "Tuya",
    description: "Haozee PIR sensor",
    white_label: [
        #{ vendor: "Immax", model: "07527L", description: "NEO Smart PIR sensor 2v1 Zigbee 3.0", fingerprint: [#{ manufacturer_name: "_TZE200_me6wtiqs" }] },
        #{ vendor: "Conecto", model: "COZIGPMS", description: "PIR Motion Sensor", fingerprint: [#{ manufacturer_name: "_TZE200_ghynnvos" }] },
    ],

    exposes: |device, options| {
        let exposes = [
            e::occupancy(),
            e::illuminance(),
        ];
        if is_dummy_device(device) || device.manufacturer_name in ["_TZE200_f1pvdgoh", "_TZE200_me6wtiqs"] {
            exposes += [
                e::battery(),
            ];
        }
        exposes
    },

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "occupancy", "trueFalse0"],
            [4, "battery", "raw"],
            [101, "illuminance", "raw"],
        ]),
    ],
});
