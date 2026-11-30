// Bega 13557 — LED lamp with adjustable LED color temperature (Tunable White - RGBW) for use in luminaires with E27 lamp base
// Port of the zigbee-herdsman-converters definition (src/devices/bega.ts, "13557").

device(#{
    zigbee_model: ["BEGA 13557 bulb E27 RGBW 805lm"],
    model: "13557",
    vendor: "Bega",
    description: "LED lamp with adjustable LED color temperature (Tunable White - RGBW) for use in luminaires with E27 lamp base",

    extend: [
        light(#{ color_temp: #{ range: [153, 556] }, color: true }),
    ],
});
