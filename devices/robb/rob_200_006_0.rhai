// ROBB ROB_200-006-0 — Zigbee LED dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-006-0").

device(#{
    zigbee_model: ["ROB_200-006-0"],
    model: "ROB_200-006-0",
    vendor: "ROBB",
    description: "Zigbee LED dimmer",

    extend: [
        light(),
    ],
});
