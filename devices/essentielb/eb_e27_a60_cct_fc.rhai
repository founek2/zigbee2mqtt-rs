// EssentielB EB-E27-A60-CCT-FC — E27 A60 CCT filament clear light bulb
// Port of the zigbee-herdsman-converters definition (src/devices/essentialb.ts, "EB-E27-A60-CCT-FC").

device(#{
    zigbee_model: ["EB-E27-A60-CCT-FC"],
    model: "EB-E27-A60-CCT-FC",
    vendor: "EssentielB",
    description: "E27 A60 CCT filament clear light bulb",

    extend: [
        light(#{ color_temp: #{ range: [153, 454] } }),
    ],
});
