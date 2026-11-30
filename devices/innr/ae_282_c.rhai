// Innr AE 282 C — Smart Bulb Colour E27 (800lm)
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "AE 282 C").

device(#{
    zigbee_model: ["AE 282 C"],
    model: "AE 282 C",
    vendor: "Innr",
    description: "Smart Bulb Colour E27 (800lm)",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 556] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
