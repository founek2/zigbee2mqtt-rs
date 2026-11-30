// Iluminize 5120.1100 — Zigbee 3.0 dimming actuator mini 1x 230V
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "5120.1100").

device(#{
    zigbee_model: ["5120.1100"],
    model: "5120.1100",
    vendor: "Iluminize",
    description: "Zigbee 3.0 dimming actuator mini 1x 230V",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
