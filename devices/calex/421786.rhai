// Calex 421786 — LED A60 Zigbee GLS-lamp
// Port of the zigbee-herdsman-converters definition (src/devices/calex.ts, "421786").

device(#{
    zigbee_model: ["EC-Z3.0-CCT"],
    model: "421786",
    vendor: "Calex",
    description: "LED A60 Zigbee GLS-lamp",

    extend: [
        light(),
    ],
});
