// Müller Licht 4041xx — tint desk lamp, white+color
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "4041xx").

device(#{
    fingerprint: [
        #{ manufacturer_name: "MLI", model_id: "Desk lamp" },
    ],
    model: "4041xx",
    vendor: "Müller Licht",
    description: "tint desk lamp, white+color",
    white_label: [
        #{ vendor: "Müller Licht", model: "404115", description: "tint Nolia desk lamp (black)" },
        #{ vendor: "Müller Licht", model: "404116", description: "tint Nolia desk lamp (white)" },
        #{ vendor: "Müller Licht", model: "404117", description: "tint Nolia desk lamp (anthracite)" },
        #{ vendor: "Müller Licht", model: "404135", description: "tint Dalia desk lamp (black)" },
        #{ vendor: "Müller Licht", model: "404136", description: "tint Dalia desk lamp (white)" },
        #{ vendor: "Müller Licht", model: "404137", description: "tint Dalia desk lamp (anthracite)" },
    ],

    extend: [
        muller_licht_light(#{ color_temp: #{ range: [153, 555] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
