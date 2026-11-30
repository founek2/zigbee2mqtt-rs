// Samotech SM309 — Zigbee dimmer 400W
// Port of the zigbee-herdsman-converters definition (src/devices/samotech.ts, "SM309").

device(#{
    zigbee_model: ["SM309"],
    model: "SM309",
    vendor: "Samotech",
    description: "Zigbee dimmer 400W",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
