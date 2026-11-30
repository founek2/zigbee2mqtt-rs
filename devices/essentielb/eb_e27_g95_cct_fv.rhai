// EssentielB EB-E27-G95-CCT-FV — Filament vintage globe light bulb
// Port of the zigbee-herdsman-converters definition (src/devices/essentialb.ts, "EB-E27-G95-CCT-FV").

device(#{
    zigbee_model: ["EB-E27-G95-CCT-FV"],
    model: "EB-E27-G95-CCT-FV",
    vendor: "EssentielB",
    description: "Filament vintage globe light bulb",

    extend: [
        light(#{ color_temp: #{ range: [153, 454] } }),
    ],
});
