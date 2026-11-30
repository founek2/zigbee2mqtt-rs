// M-ELEC ML-ST-BP-DIM — Stitchy dim mechanism
// Port of the zigbee-herdsman-converters definition (src/devices/m_elec.ts, "ML-ST-BP-DIM").

device(#{
    zigbee_model: ["ML-ST-BP-DIM"],
    model: "ML-ST-BP-DIM",
    vendor: "M-ELEC",
    description: "Stitchy dim mechanism",

    extend: [
        light(#{ effect: false }),
    ],
});
