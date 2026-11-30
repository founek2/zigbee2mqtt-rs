// Centralite 3420-G — 3-Series night light repeater
// Port of the zigbee-herdsman-converters definition (src/devices/centralite.ts, "3420-G").

device(#{
    zigbee_model: ["3420"],
    model: "3420-G",
    vendor: "Centralite",
    description: "3-Series night light repeater",

    extend: [
        light(),
    ],
});
