// Samotech SM315 — Zigbee rotary cord dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/samotech.ts, "SM315").

device(#{
    zigbee_model: ["SM315"],
    model: "SM315",
    vendor: "Samotech",
    description: "Zigbee rotary cord dimmer",

    extend: [
        light(#{ configure_reporting: true, effect: false, power_on_behavior: false }),
    ],
});
