// Sengled E21-N14A — Smart light bulb, dimmable 5000K, E26/A19
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E21-N14A").

device(#{
    zigbee_model: ["E21-N14A"],
    model: "E21-N14A",
    vendor: "Sengled",
    description: "Smart light bulb, dimmable 5000K, E26/A19",
    ota: true,

    extend: [
        light(#{ effect: false, power_on_behavior: false }),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
