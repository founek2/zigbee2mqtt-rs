// Paulmann 94842 — Outdoor lighting Zigbee motion detector
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "94842").

device(#{
    zigbee_model: ["94842"],
    model: "94842",
    vendor: "Paulmann",
    description: "Outdoor lighting Zigbee motion detector",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
