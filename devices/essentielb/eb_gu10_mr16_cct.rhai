// EssentielB EB-GU10-MR16-CCT — GU10 MR16 CCT light bulb
// Port of the zigbee-herdsman-converters definition (src/devices/essentialb.ts, "EB-GU10-MR16-CCT").

device(#{
    zigbee_model: ["EB-GU10-MR16-CCT"],
    model: "EB-GU10-MR16-CCT",
    vendor: "EssentielB",
    description: "GU10 MR16 CCT light bulb",

    extend: [
        light(#{ color_temp: #{ range: [153, 454] } }),
    ],
});
