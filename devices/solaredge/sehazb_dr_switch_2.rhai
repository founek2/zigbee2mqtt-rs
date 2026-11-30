// SolarEdge SEHAZB-DR-SWITCH-2 — Smart energy switch
// Port of the zigbee-herdsman-converters definition (src/devices/solaredge.ts, "SEHAZB-DR-SWITCH-2").

device(#{
    zigbee_model: ["SE-SW"],
    model: "SEHAZB-DR-SWITCH-2",
    vendor: "SolarEdge",
    description: "Smart energy switch",

    extend: [
        on_off(),
    ],
});
