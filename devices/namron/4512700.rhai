// Namron 4512700 — Zigbee dimmer 400W
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512700").

device(#{
    zigbee_model: ["4512700"],
    model: "4512700",
    vendor: "Namron",
    description: "Zigbee dimmer 400W",
    ota: true,

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
