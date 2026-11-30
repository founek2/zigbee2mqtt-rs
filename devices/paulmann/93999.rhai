// Paulmann 93999 — Plug Shine Zigbee controller
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "93999").

device(#{
    zigbee_model: ["H036-0001"],
    fingerprint: [
        #{ manufacturer_name: "Paulmann Licht GmbH", model_id: "Dimmable" },
    ],
    model: "93999",
    vendor: "Paulmann",
    description: "Plug Shine Zigbee controller",

    extend: [
        light(),
    ],
});
