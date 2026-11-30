// Excellux ZG-102MV — Contact sensor and vibration sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZG-102MV").

device(#{
    fingerprint: [
        #{ model_id: "Excellux", manufacturer_name: "CAT0001" },
    ],
    model: "ZG-102MV",
    vendor: "Excellux",
    description: "Contact sensor and vibration sensor",

    exposes: [
        e::contact(),
        e::binary("vibration", access::STATE, true, false).with_description("Vibration state, true: vibration detected, false: no vibration"),
        e::battery(),
        e::numeric("vibration_sensitivity", access::STATE_SET).with_description("Vibration sensitivity").with_value_min(0).with_value_max(50).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [4, "battery", "raw"],
            [7, "contact", "trueFalseInvert"],
            [3, "vibration", "raw"],
            [6, "vibration_sensitivity", "raw"],
        ]),
    ],
});
