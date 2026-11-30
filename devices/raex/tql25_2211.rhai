// Raex TQL25-2211 — Tubular motor
// Port of the zigbee-herdsman-converters definition (src/devices/raex.ts, "TQL25-2211").

device(#{
    zigbee_model: ["TQL25-2211"],
    model: "TQL25-2211",
    vendor: "Raex",
    description: "Tubular motor",

    extend: [
        battery(),
        window_covering(#{ controls: ["lift"] }),
    ],
});
