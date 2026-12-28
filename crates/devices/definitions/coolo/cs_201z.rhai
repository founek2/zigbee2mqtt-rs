// COOLO CS-201Z — Soil moisture sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "CS-201Z").

device(#{
    zigbee_model: ["ZG-303Z", "AY-303Z", "AY-302Z"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_npj9bug3" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_wrmhp6b3" },
    ],
    model: "CS-201Z",
    vendor: "COOLO",
    description: "Soil moisture sensor",
    white_label: [
        #{ vendor: "AOYAN", model: "AY-303Z", description: "Soil moisture sensor", fingerprint: [#{ model_id: "AY-303Z", manufacturer_name: "AOYAN  " }] },
        #{ vendor: "AOYAN", model: "AY-302Z", description: "Soil moisture sensor", fingerprint: [#{ model_id: "AY-302Z", manufacturer_name: "AOYAN  " }] },
    ],

    exposes: |device, options| {
        let exposes = [
            e::binary("dry", access::STATE, true, false).with_description("Water shortage warning"),
            e::temperature(),
        ];
        if is_dummy_device(device) || device.model_id == "AY-302Z" {
            exposes += [
                e::numeric("soil_moisture", access::STATE).with_unit("%").with_description("Measured soil moisture value"),
                tuya::exposes::temperature_unit(),
                tuya::exposes::temperature_calibration(),
            ];
        } else {
            exposes += [
                e::humidity(),
                e::numeric("soil_moisture", access::STATE).with_unit("%").with_description("Measured soil moisture value"),
                tuya::exposes::temperature_unit(),
                tuya::exposes::temperature_calibration(),
                tuya::exposes::humidity_calibration(),
            ];
        }
        exposes += [
            tuya::exposes::soil_calibration(),
            tuya::exposes::temperature_sampling(),
            tuya::exposes::soil_sampling(),
            tuya::exposes::soil_warning(),
            e::battery(),
        ];
        exposes
    },

    extend: [
        tuya::base(),
        tuya::datapoints([
            [106, "dry", "raw"],
            [5, "temperature", "divideBy10"],
            [109, "humidity", "raw"],
            [3, "soil_moisture", "raw"],
            [15, "battery", "raw"],
            [9, "temperature_unit", "temperatureUnit"],
            [104, "temperature_calibration", "divideBy10"],
            [105, "humidity_calibration", "raw"],
            [102, "soil_calibration", "raw"],
            [111, "temperature_sampling", "raw"],
            [112, "soil_sampling", "raw"],
            [110, "soil_warning", "raw"],
        ]),
        identify(#{ is_sleepy: true }),
    ],
});
