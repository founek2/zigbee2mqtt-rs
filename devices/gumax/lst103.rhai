// Gumax LST103 — Gumax lighting system
// Port of the zigbee-herdsman-converters definition (src/devices/gumax.ts, "LST103").

device(#{
    zigbee_model: ["LST103"],
    model: "LST103",
    vendor: "Gumax",
    description: "Gumax lighting system",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
