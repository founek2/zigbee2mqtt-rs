// Nue / 3A HGZB-06A — Smart 7W E27 light bulb
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-06A").

device(#{
    zigbee_model: ["FNB56-ZCW25FB1.6", "FNB56-ZCW25FB2.1"],
    model: "HGZB-06A",
    vendor: "Nue / 3A",
    description: "Smart 7W E27 light bulb",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
