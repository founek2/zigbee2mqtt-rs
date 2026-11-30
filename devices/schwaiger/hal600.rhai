// Schwaiger HAL600 — LED candle bulb E14 470 lumen, dimmable, color, white 2700K
// Port of the zigbee-herdsman-converters definition (src/devices/schwaiger.ts, "HAL600").

device(#{
    zigbee_model: ["ZBT-DIMLight-Candle0800"],
    model: "HAL600",
    vendor: "Schwaiger",
    description: "LED candle bulb E14 470 lumen, dimmable, color, white 2700K",

    extend: [
        light(),
    ],
});
