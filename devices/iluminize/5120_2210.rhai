// Iluminize 5120.2210 — Zigbee 3.0 actuator mini 1x 230V
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "5120.2210").

device(#{
    zigbee_model: ["5120.2210"],
    model: "5120.2210",
    vendor: "Iluminize",
    description: "Zigbee 3.0 actuator mini 1x 230V",

    extend: [
        on_off(),
    ],
});
