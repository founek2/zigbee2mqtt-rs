// Shenzhen Homa HLC821-Z-SC — Zigbee AC phase-cut dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/shenzhen_homa.ts, "HLC821-Z-SC").

device(#{
    zigbee_model: ["HOMA1031"],
    model: "HLC821-Z-SC",
    vendor: "Shenzhen Homa",
    description: "Zigbee AC phase-cut dimmer",

    extend: [
        light(),
    ],
});
