// M-ELEC ML-ST-D200 — Stitchy dim switchable wall module
// Port of the zigbee-herdsman-converters definition (src/devices/m_elec.ts, "ML-ST-D200").

device(#{
    zigbee_model: ["ML-ST-D200"],
    model: "ML-ST-D200",
    vendor: "M-ELEC",
    description: "Stitchy dim switchable wall module",

    extend: [
        light(),
    ],
});
