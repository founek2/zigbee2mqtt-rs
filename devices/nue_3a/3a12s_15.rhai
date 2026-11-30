// Nue / 3A 3A12S-15 — Smart Zigbee 3.0 strip light controller
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "3A12S-15").

device(#{
    zigbee_model: ["LXT56-LS27LX1.4", "LXT56-LS27LX1.7"],
    model: "3A12S-15",
    vendor: "Nue / 3A",
    description: "Smart Zigbee 3.0 strip light controller",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
