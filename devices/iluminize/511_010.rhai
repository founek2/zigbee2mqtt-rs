// Iluminize 511.010 — Zigbee LED-Controller
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "511.010").

device(#{
    zigbee_model: ["511.010"],
    model: "511.010",
    vendor: "Iluminize",
    description: "Zigbee LED-Controller",

    extend: [
        light(),
    ],
});
