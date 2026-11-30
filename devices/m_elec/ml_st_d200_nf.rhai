// M-ELEC ML-ST-D200-NF — Stitchy dim neutral free switchable wall module
// Port of the zigbee-herdsman-converters definition (src/devices/m_elec.ts, "ML-ST-D200-NF").

device(#{
    zigbee_model: ["ML-ST-D200-NF"],
    model: "ML-ST-D200-NF",
    vendor: "M-ELEC",
    description: "Stitchy dim neutral free switchable wall module",

    extend: [
        light(),
    ],
});
