// Iluminize 5121.10 — Rotary dimmer with integrated Zigbee 3.0 dimming actuator
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "5121.10").

device(#{
    zigbee_model: ["5121.10"],
    model: "5121.10",
    vendor: "Iluminize",
    description: "Rotary dimmer with integrated Zigbee 3.0 dimming actuator",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
