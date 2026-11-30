// Namron 1402767 — Zigbee LED dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "1402767").

device(#{
    zigbee_model: ["1402767"],
    model: "1402767",
    vendor: "Namron",
    description: "Zigbee LED dimmer",
    disable_default_response: true,

    extend: [
        light(#{ effect: false, configure_reporting: true }),
        force_power_source("Mains (single phase)"),
    ],
});
