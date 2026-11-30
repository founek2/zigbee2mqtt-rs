// Villeroy & Boch C5850000 — Subway 3.0 Zigbee home automation kit
// Port of the zigbee-herdsman-converters definition (src/devices/villeroy_boch.ts, "C5850000").

device(#{
    zigbee_model: ["5991711", "5991713"],
    model: "C5850000",
    vendor: "Villeroy & Boch",
    description: "Subway 3.0 Zigbee home automation kit",

    extend: [
        light(#{ color_temp: #{ range: [160, 450] } }),
    ],
});
