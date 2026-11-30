// EssentielB EB-E27-ST64-CCT-FV — Filament vintage edison light bulb
// Port of the zigbee-herdsman-converters definition (src/devices/essentialb.ts, "EB-E27-ST64-CCT-FV").

device(#{
    zigbee_model: ["EB-E27-ST64-CCT-FV"],
    model: "EB-E27-ST64-CCT-FV",
    vendor: "EssentielB",
    description: "Filament vintage edison light bulb",

    extend: [
        light(#{ color_temp: #{ range: [153, 454] } }),
    ],
});
