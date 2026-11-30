// Hilux DZ8 — Spot 7W
// Port of the zigbee-herdsman-converters definition (src/devices/hilux.ts, "DZ8").

device(#{
    zigbee_model: ["Hilux DZ8"],
    model: "DZ8",
    vendor: "Hilux",
    description: "Spot 7W",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, power_on_behavior: false }),
    ],
});
