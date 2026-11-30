// Namron 1402769 — Zigbee LED dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "1402769").

device(#{
    zigbee_model: ["1402769"],
    model: "1402769",
    vendor: "Namron",
    description: "Zigbee LED dimmer",
    ota: true,

    extend: [
        light(#{ configure_reporting: true }),
        force_power_source("Mains (single phase)"),
    ],
});
