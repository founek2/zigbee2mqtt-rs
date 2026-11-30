// Villeroy & Boch C0040000 — Zigbee home automation kit for mirror
// Port of the zigbee-herdsman-converters definition (src/devices/villeroy_boch.ts, "C0040000").

device(#{
    zigbee_model: ["EC1300"],
    model: "C0040000",
    vendor: "Villeroy & Boch",
    description: "Zigbee home automation kit for mirror",

    extend: [
        light(#{ color_temp: #{ range: [160, 450] } }),
    ],
});
