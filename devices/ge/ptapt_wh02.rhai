// GE PTAPT-WH02 — Quirky smart switch
// Port of the zigbee-herdsman-converters definition (src/devices/ge.ts, "PTAPT-WH02").

device(#{
    zigbee_model: ["Smart Switch"],
    model: "PTAPT-WH02",
    vendor: "GE",
    description: "Quirky smart switch",
    endpoints: #{ "default": 2 },

    extend: [
        on_off(),
    ],
});
