// Konke KK-QD-Y01w — Spotlight driver (cw mode)
// Port of the zigbee-herdsman-converters definition (src/devices/konke.ts, "KK-QD-Y01w").

device(#{
    zigbee_model: ["3AFE2610010C0021"],
    model: "KK-QD-Y01w",
    vendor: "Konke",
    description: "Spotlight driver (cw mode)",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
