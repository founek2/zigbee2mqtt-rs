// EcoDim ECO-DIM.13 — Dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/ecodim.ts, "ECO-DIM.13").

device(#{
    zigbee_model: ["eco-dim13-zigbee"],
    model: "ECO-DIM.13",
    vendor: "EcoDim",
    description: "Dimmer",

    extend: [
        light(),
    ],
});
