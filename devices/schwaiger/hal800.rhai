// Schwaiger HAL800 — LED candle bulb E14 470 lumen, dimmable, color, white 1800-6500K
// Port of the zigbee-herdsman-converters definition (src/devices/schwaiger.ts, "HAL800").

device(#{
    zigbee_model: ["ZBT-RGBWLight-C4700114"],
    model: "HAL800",
    vendor: "Schwaiger",
    description: "LED candle bulb E14 470 lumen, dimmable, color, white 1800-6500K",

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: true }),
    ],
});
