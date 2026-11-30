// Namron 4512788 — Zigbee smart plug dimmer 150W
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512788").

device(#{
    zigbee_model: ["4512788"],
    model: "4512788",
    vendor: "Namron",
    description: "Zigbee smart plug dimmer 150W",

    extend: [
        light(#{ effect: false, configure_reporting: true }),
        electricity_meter(#{ cluster: "electrical" }),
    ],
});
