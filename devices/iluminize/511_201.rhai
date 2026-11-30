// Iluminize 511.201 — Zigbee 3.0 dimming actuator mini 1x 230V
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "511.201").

device(#{
    zigbee_model: ["511.201"],
    model: "511.201",
    vendor: "Iluminize",
    description: "Zigbee 3.0 dimming actuator mini 1x 230V",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
