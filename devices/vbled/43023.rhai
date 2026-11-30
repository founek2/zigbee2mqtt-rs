// VBLED 43023 — Zigbee AC phase-cut dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/vbled.ts, "43023").

device(#{
    zigbee_model: ["43023"],
    model: "43023",
    vendor: "VBLED",
    description: "Zigbee AC phase-cut dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
