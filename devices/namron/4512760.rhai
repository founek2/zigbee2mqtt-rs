// Namron 4512760 — Zigbee dimmer 400W
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512760").

device(#{
    zigbee_model: ["4512760"],
    model: "4512760",
    vendor: "Namron",
    description: "Zigbee dimmer 400W",
    ota: true,

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(#{ voltage: false, current: false }),
    ],
});
