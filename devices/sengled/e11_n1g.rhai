// Sengled E11-N1G — Vintage LED edison bulb (ST19)
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E11-N1G").

device(#{
    zigbee_model: ["E11-N1G"],
    model: "E11-N1G",
    vendor: "Sengled",
    description: "Vintage LED edison bulb (ST19)",
    ota: true,

    extend: [
        light(#{ effect: false, power_on_behavior: false }),
    ],
});
