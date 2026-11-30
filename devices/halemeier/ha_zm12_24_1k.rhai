// Halemeier HA-ZM12/24-1K — 1-channel smart receiver
// Port of the zigbee-herdsman-converters definition (src/devices/halemeier.ts, "HA-ZM12/24-1K").

device(#{
    zigbee_model: ["HA-ZM12/24-1K"],
    model: "HA-ZM12/24-1K",
    vendor: "Halemeier",
    description: "1-channel smart receiver",

    extend: [
        light(),
    ],
});
