// Namron 3802967 — Led bulb 6w RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "3802967").

device(#{
    zigbee_model: ["3802967"],
    model: "3802967",
    vendor: "Namron",
    description: "Led bulb 6w RGBW",

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: true }),
    ],
});
