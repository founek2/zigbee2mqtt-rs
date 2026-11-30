// Innr BB 287 C — Smart Bulb Colour E27 1210lm
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "BB 287 C").

device(#{
    zigbee_model: ["BB 287 C"],
    model: "BB 287 C",
    vendor: "Innr",
    description: "Smart Bulb Colour E27 1210lm",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 556] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
