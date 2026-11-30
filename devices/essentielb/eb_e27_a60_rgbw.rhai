// EssentielB EB-E27-A60-RGBW — E27 A60 RGBW light bulb
// Port of the zigbee-herdsman-converters definition (src/devices/essentialb.ts, "EB-E27-A60-RGBW").

device(#{
    zigbee_model: ["EB-E27-A60-RGBW"],
    model: "EB-E27-A60-RGBW",
    vendor: "EssentielB",
    description: "E27 A60 RGBW light bulb",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true }),
    ],
});
