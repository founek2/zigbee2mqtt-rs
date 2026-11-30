// Sengled E1F-N9G — Smart LED filament candle (E12)
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E1F-N9G").

device(#{
    zigbee_model: ["E1F-N9G"],
    model: "E1F-N9G",
    vendor: "Sengled",
    description: "Smart LED filament candle (E12)",
    ota: true,

    extend: [
        light(#{ effect: false, power_on_behavior: false }),
    ],
});
