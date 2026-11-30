// Light Solutions 200106V3 — Zigbee switch 200W
// Port of the zigbee-herdsman-converters definition (src/devices/lightsolutions.ts, "200106V3").

device(#{
    zigbee_model: ["91-948"],
    model: "200106V3",
    vendor: "Light Solutions",
    description: "Zigbee switch 200W",

    extend: [
        on_off(),
    ],
});
