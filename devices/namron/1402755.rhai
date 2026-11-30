// Namron 1402755 — Zigbee LED dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "1402755").

device(#{
    zigbee_model: ["1402755"],
    model: "1402755",
    vendor: "Namron",
    description: "Zigbee LED dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
