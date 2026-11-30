// Innr BB 282 C — B22 bulb RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "BB 282 C").

device(#{
    zigbee_model: ["BB 282 C"],
    model: "BB 282 C",
    vendor: "Innr",
    description: "B22 bulb RGBW",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 556] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
