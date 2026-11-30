// EssentielB EB-E27-A60-CCT — E27 A60 CCT light bulb
// Port of the zigbee-herdsman-converters definition (src/devices/essentialb.ts, "EB-E27-A60-CCT").

device(#{
    zigbee_model: ["EB-E27-A60-CCT"],
    model: "EB-E27-A60-CCT",
    vendor: "EssentielB",
    description: "E27 A60 CCT light bulb",

    extend: [
        light(#{ color_temp: #{ range: [153, 454] } }),
    ],
});
