// Innr OSL 140 C — Outdoor smart spot XL color
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "OSL 140 C").

device(#{
    zigbee_model: ["OSL 140 C"],
    model: "OSL 140 C",
    vendor: "Innr",
    description: "Outdoor smart spot XL color",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [100, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
