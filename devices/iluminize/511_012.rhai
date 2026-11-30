// Iluminize 511.012 — Zigbee LED-Controller
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "511.012").

device(#{
    zigbee_model: ["511.012"],
    model: "511.012",
    vendor: "Iluminize",
    description: "Zigbee LED-Controller",

    extend: [
        light(),
    ],
});
