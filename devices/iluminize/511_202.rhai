// Iluminize 511.202 — Zigbee 3.0 switch mini 1x230V, 200W/400W
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "511.202").

device(#{
    zigbee_model: ["511.202"],
    model: "511.202",
    vendor: "Iluminize",
    description: "Zigbee 3.0 switch mini 1x230V, 200W/400W",

    extend: [
        on_off(),
    ],
});
