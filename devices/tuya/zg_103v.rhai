// Excellux ZG-103V — Vibration sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZG-103V").

device(#{
    fingerprint: [
        #{ model_id: "Excellux", manufacturer_name: "VABRATE" },
    ],
    model: "ZG-103V",
    vendor: "Excellux",
    description: "Vibration sensor",

    exposes: [
        e::binary("vibration", access::STATE, true, false).with_description("Vibration state"),
        e::battery(),
        e::numeric("vibration_sensitivity", access::STATE_SET).with_description("Vibration sensitivity").with_value_min(0).with_value_max(50).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [4, "battery", "raw"],
            [3, "vibration", "raw"],
            [6, "vibration_sensitivity", "raw"],
        ]),
    ],
});
