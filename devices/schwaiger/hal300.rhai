// Schwaiger HAL300 — Tint LED bulb E27 806 lumen, dimmable, color, white 1800-6500K
// Port of the zigbee-herdsman-converters definition (src/devices/schwaiger.ts, "HAL300").

device(#{
    zigbee_model: ["ZBT-RGBWLight-GLS0844", "HAL300"],
    model: "HAL300",
    vendor: "Schwaiger",
    description: "Tint LED bulb E27 806 lumen, dimmable, color, white 1800-6500K",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
