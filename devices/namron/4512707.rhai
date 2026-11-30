// Namron 4512707 — Zigbee LED-Controller
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512707").

device(#{
    fingerprint: [
        #{ model_id: "DIM Lighting", manufacturer_name: "Namron As" },
    ],
    model: "4512707",
    vendor: "Namron",
    description: "Zigbee LED-Controller",

    extend: [
        light(),
    ],
});
