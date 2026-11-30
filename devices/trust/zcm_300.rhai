// Trust ZCM-300 — Zigbee smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/trust.ts, "ZCM-300").

device(#{
    zigbee_model: ["Built-in Dimmer"],
    model: "ZCM-300",
    vendor: "Trust",
    description: "Zigbee smart dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
