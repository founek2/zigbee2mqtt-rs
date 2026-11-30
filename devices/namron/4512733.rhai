// Namron 4512733 — Zigbee dimmer 2-pol 400W
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512733").

device(#{
    zigbee_model: ["4512733"],
    model: "4512733",
    vendor: "Namron",
    description: "Zigbee dimmer 2-pol 400W",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
