// Innr OSL 132 C — Outdoor smart spot color
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "OSL 132 C").

device(#{
    zigbee_model: ["OSL 132 C"],
    model: "OSL 132 C",
    vendor: "Innr",
    description: "Outdoor smart spot color",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [100, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
