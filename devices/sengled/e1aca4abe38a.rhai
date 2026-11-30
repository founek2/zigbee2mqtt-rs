// Sengled E1ACA4ABE38A — Element downlight smart LED bulb
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E1ACA4ABE38A").

device(#{
    zigbee_model: ["E1A-AC2"],
    model: "E1ACA4ABE38A",
    vendor: "Sengled",
    description: "Element downlight smart LED bulb",
    ota: true,

    extend: [
        light(#{ effect: false, power_on_behavior: false }),
    ],
});
