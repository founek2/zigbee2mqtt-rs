// Micro Matic Norge AS ZB250 — Zigbee dimmer for LED
// Port of the zigbee-herdsman-converters definition (src/devices/micromatic.ts, "ZB250").

device(#{
    zigbee_model: ["SZ1000"],
    model: "ZB250",
    vendor: "Micro Matic Norge AS",
    description: "Zigbee dimmer for LED",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
    ],
});
