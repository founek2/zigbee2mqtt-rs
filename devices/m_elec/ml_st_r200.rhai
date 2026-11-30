// M-ELEC ML-ST-R200 — Stitchy switchable wall module
// Port of the zigbee-herdsman-converters definition (src/devices/m_elec.ts, "ML-ST-R200").

device(#{
    zigbee_model: ["ML-ST-R200"],
    model: "ML-ST-R200",
    vendor: "M-ELEC",
    description: "Stitchy switchable wall module",

    extend: [
        on_off(),
    ],
});
