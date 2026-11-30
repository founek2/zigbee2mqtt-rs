// Namron 4512708 — Zigbee LED dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512708").

device(#{
    zigbee_model: ["4512708"],
    model: "4512708",
    vendor: "Namron",
    description: "Zigbee LED dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
