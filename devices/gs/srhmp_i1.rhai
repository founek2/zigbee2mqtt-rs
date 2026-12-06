// GS SRHMP-I1 — Siren
// Port of the zigbee-herdsman-converters definition (src/devices/gs.ts, "SRHMP-I1").

device(#{
    zigbee_model: ["SRHMP-I1"],
    model: "SRHMP-I1",
    vendor: "GS",
    description: "Siren",
    disable_default_response: true,

    extend: [
        ias_warning(),
        battery(),
    ],
});
