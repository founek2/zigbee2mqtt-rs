// Innr RB 256 C — Smart Mini Bulb Colour E14
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 256 C").

device(#{
    zigbee_model: ["RB 256 C"],
    model: "RB 256 C",
    vendor: "Innr",
    description: "Smart Mini Bulb Colour E14",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 556] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
