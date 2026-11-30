// Climax PSS-23ZBS — Power plug
// Port of the zigbee-herdsman-converters definition (src/devices/climax.ts, "PSS-23ZBS").

device(#{
    zigbee_model: ["PSS_00.00.00.15TC"],
    model: "PSS-23ZBS",
    vendor: "Climax",
    description: "Power plug",

    extend: [
        on_off(),
    ],
});
