// Linkind ZL1000701-27-EU-V1A02 — Zigbee A60 filament bulb 6.3W
// Port of the zigbee-herdsman-converters definition (src/devices/linkind.ts, "ZL1000701-27-EU-V1A02").

device(#{
    zigbee_model: ["ZBT-DIMLight-D0120"],
    model: "ZL1000701-27-EU-V1A02",
    vendor: "Linkind",
    description: "Zigbee A60 filament bulb 6.3W",

    extend: [
        light(),
    ],
});
