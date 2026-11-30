// Wisdom DMZ250 — Zigbee led dimmer 5-250 Watt
// Port of the zigbee-herdsman-converters definition (src/devices/wisdom.ts, "DMZ250").

device(#{
    zigbee_model: ["HK-DIM-SW"],
    model: "DMZ250",
    vendor: "Wisdom",
    description: "Zigbee led dimmer 5-250 Watt",

    extend: [
        light(),
    ],
});
