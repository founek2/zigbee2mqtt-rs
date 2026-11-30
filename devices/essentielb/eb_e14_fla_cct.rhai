// EssentielB EB-E14-FLA-CCT — E14 flame CCT light bulb
// Port of the zigbee-herdsman-converters definition (src/devices/essentialb.ts, "EB-E14-FLA-CCT").

device(#{
    zigbee_model: ["EB-E14-FLA-CCT"],
    model: "EB-E14-FLA-CCT",
    vendor: "EssentielB",
    description: "E14 flame CCT light bulb",

    extend: [
        light(#{ color_temp: #{ range: [153, 454] } }),
    ],
});
