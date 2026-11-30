// Iluminize 5120.2110 — Zigbee 3.0 dimming actuator mini 1x 230V
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "5120.2110").

device(#{
    zigbee_model: ["5120.2110"],
    model: "5120.2110",
    vendor: "Iluminize",
    description: "Zigbee 3.0 dimming actuator mini 1x 230V",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
