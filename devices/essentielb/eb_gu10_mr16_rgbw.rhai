// EssentielB EB-GU10-MR16-RGBW — GU10 MR16 RGBW light bulb
// Port of the zigbee-herdsman-converters definition (src/devices/essentialb.ts, "EB-GU10-MR16-RGBW").

device(#{
    zigbee_model: ["EB-GU10-MR16-RGBW"],
    model: "EB-GU10-MR16-RGBW",
    vendor: "EssentielB",
    description: "GU10 MR16 RGBW light bulb",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true }),
    ],
});
