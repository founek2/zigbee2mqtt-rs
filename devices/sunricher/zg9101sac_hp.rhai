// Sunricher ZG9101SAC-HP — Zigbee AC phase-cut dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "ZG9101SAC-HP").

device(#{
    zigbee_model: ["ZG9101SAC-HP"],
    model: "ZG9101SAC-HP",
    vendor: "Sunricher",
    description: "Zigbee AC phase-cut dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
