// ROBB ROB_200-063-0 — Zigbee 0-10V PWM dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-063-0").

device(#{
    zigbee_model: ["ROB_200-063-0"],
    model: "ROB_200-063-0",
    vendor: "ROBB",
    description: "Zigbee 0-10V PWM dimmer",

    extend: [
        light(),
    ],
});
