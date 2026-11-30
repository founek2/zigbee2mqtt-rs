// ORVIBO DTZ09039 — Downlight (Q series)
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "DTZ09039").

device(#{
    zigbee_model: ["1a20628504bf48c88ed698fe96b7867c"],
    model: "DTZ09039",
    vendor: "ORVIBO",
    description: "Downlight (Q series)",

    extend: [
        light(),
    ],
});
