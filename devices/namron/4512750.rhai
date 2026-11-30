// Namron 4512750 — Zigbee dimmer 2.0
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512750").

device(#{
    zigbee_model: ["4512750", "4512751"],
    model: "4512750",
    vendor: "Namron",
    description: "Zigbee dimmer 2.0",
    white_label: [
        #{ vendor: "Namron", model: "4512751", description: "Zigbee dimmer 2.0", fingerprint: [#{ model_id: "4512751" }] },
    ],
    ota: true,

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
