// EssentielB EB-E14-P45-RGBW — Smart LED bulb
// Port of the zigbee-herdsman-converters definition (src/devices/essentialb.ts, "EB-E14-P45-RGBW").

device(#{
    zigbee_model: ["EB-E14-P45-RGBW"],
    model: "EB-E14-P45-RGBW",
    vendor: "EssentielB",
    description: "Smart LED bulb",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true }),
    ],
});
