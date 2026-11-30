// Villeroy & Boch EC1366 — My View mirror cabinet
// Port of the zigbee-herdsman-converters definition (src/devices/villeroy_boch.ts, "EC1366").

device(#{
    zigbee_model: ["EC1366"],
    model: "EC1366",
    vendor: "Villeroy & Boch",
    description: "My View mirror cabinet",

    extend: [
        light(#{ color_temp: #{ range: [153, 500] } }),
    ],
});
