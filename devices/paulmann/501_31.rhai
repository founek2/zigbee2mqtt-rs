// Paulmann 501.31 — Smart plug for Euro- and Schuko-sockets
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "501.31").

device(#{
    zigbee_model: ["50131"],
    model: "501.31",
    vendor: "Paulmann",
    description: "Smart plug for Euro- and Schuko-sockets",

    extend: [
        on_off(),
    ],
});
