// Envilar 5491 — Dimmable driver
// Port of the zigbee-herdsman-converters definition (src/devices/envilar.ts, "5491").

device(#{
    zigbee_model: ["5491"],
    model: "5491",
    vendor: "Envilar",
    description: "Dimmable driver",

    extend: [
        light(#{ color_temp: #{ range: [160, 450] } }),
    ],
});
