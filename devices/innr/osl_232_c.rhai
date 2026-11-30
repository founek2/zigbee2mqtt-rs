// Innr OSL 232 C — Outdoor Smart Spot White & Colour
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "OSL 232 C").

device(#{
    zigbee_model: ["OSL 232 C"],
    model: "OSL 232 C",
    vendor: "Innr",
    description: "Outdoor Smart Spot White & Colour",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [50, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
