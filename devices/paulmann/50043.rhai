// Paulmann 50043 — SmartHome Zigbee Cephei Switch Controller
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "50043").

device(#{
    zigbee_model: ["Switch Controller"],
    model: "50043",
    vendor: "Paulmann",
    description: "SmartHome Zigbee Cephei Switch Controller",

    extend: [
        on_off(),
    ],
});
