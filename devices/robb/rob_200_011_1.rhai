// ROBB ROB_200-011-1 — Pro Zigbee Dimmer 400W
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-011-1").

device(#{
    zigbee_model: ["ROB_200-011-1"],
    model: "ROB_200-011-1",
    vendor: "ROBB",
    description: "Pro Zigbee Dimmer 400W",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
    ],
});
