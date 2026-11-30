// Iluminize 511.10 — Zigbee LED-Controller
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "511.10").

device(#{
    fingerprint: [
        #{ model_id: "DIM Lighting", manufacturer_name: "Iluminize" },
        #{ model_id: "DIM Lighting", manufacturer_name: "Sunricher" },
    ],
    model: "511.10",
    vendor: "Iluminize",
    description: "Zigbee LED-Controller",

    extend: [
        light(),
    ],
});
