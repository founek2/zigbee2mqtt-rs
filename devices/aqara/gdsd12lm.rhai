// Aqara GDSD12LM — Track light V1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "GDSD12LM").

device(#{
    zigbee_model: ["lumi.light.acn037"],
    model: "GDSD12LM",
    vendor: "Aqara",
    description: "Track light V1",
    white_label: [
        #{ vendor: "Aqara", model: "GDGSD13LM", description: "Track grille light V1 (12-head)" },
    ],

    extend: [
        light(#{ color_temp: #{ range: [166, 370] } }),
        electricity_meter(),
        identify(),
    ],
});
