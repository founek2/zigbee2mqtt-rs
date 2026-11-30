// Bega 85000 — Wired Garden LED Spotlight color temperature (Tunable White - RGBW)
// Port of the zigbee-herdsman-converters definition (src/devices/bega.ts, "85000").

device(#{
    zigbee_model: ["BEGA 85000 Garden Spotlight"],
    model: "85000",
    vendor: "Bega",
    description: "Wired Garden LED Spotlight color temperature (Tunable White - RGBW)",

    extend: [
        light(#{ color_temp: #{ range: [50, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
