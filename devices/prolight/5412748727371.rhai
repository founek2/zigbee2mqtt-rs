// Prolight 5412748727371 — E27 white and colour bulb
// Port of the zigbee-herdsman-converters definition (src/devices/prolight.ts, "5412748727371").

device(#{
    zigbee_model: ["PROLIGHT E27 WHITE AND COLOUR"],
    model: "5412748727371",
    vendor: "Prolight",
    description: "E27 white and colour bulb",

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: true }),
    ],
});
