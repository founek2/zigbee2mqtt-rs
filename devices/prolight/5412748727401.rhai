// Prolight 5412748727401 — GU10 white and colour spot
// Port of the zigbee-herdsman-converters definition (src/devices/prolight.ts, "5412748727401").

device(#{
    zigbee_model: ["PROLIGHT GU10 WHITE AND COLOUR"],
    model: "5412748727401",
    vendor: "Prolight",
    description: "GU10 white and colour spot",

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: true }),
    ],
});
