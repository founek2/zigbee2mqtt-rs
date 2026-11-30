// Belkin F7C033 — WeMo smart LED bulb
// Port of the zigbee-herdsman-converters definition (src/devices/belkin.ts, "F7C033").

device(#{
    zigbee_model: ["MZ100"],
    model: "F7C033",
    vendor: "Belkin",
    description: "WeMo smart LED bulb",

    extend: [
        light(),
    ],
});
