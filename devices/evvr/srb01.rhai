// Evvr SRB01 — In-wall relay switch
// Port of the zigbee-herdsman-converters definition (src/devices/evvr.ts, "SRB01").

device(#{
    zigbee_model: ["SRB01", "SRB01A"],
    model: "SRB01",
    vendor: "Evvr",
    description: "In-wall relay switch",

    extend: [
        on_off(),
    ],
});
