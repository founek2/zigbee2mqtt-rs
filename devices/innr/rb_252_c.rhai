// Innr RB 252 C — Smart bulb Candle Colour E14
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 252 C").

device(#{
    zigbee_model: ["RB 252 C"],
    model: "RB 252 C",
    vendor: "Innr",
    description: "Smart bulb Candle Colour E14",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 556] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
