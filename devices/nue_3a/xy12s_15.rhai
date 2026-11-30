// Nue / 3A XY12S-15 — Smart light controller RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "XY12S-15").

device(#{
    zigbee_model: ["FNB56-ZCW25FB1.9"],
    model: "XY12S-15",
    vendor: "Nue / 3A",
    description: "Smart light controller RGBW",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
