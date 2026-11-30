// Shenzhen Homa HLC833-Z-SC — Wireless dimmable controller
// Port of the zigbee-herdsman-converters definition (src/devices/shenzhen_homa.ts, "HLC833-Z-SC").

device(#{
    zigbee_model: ["HOMA1064", "012"],
    model: "HLC833-Z-SC",
    vendor: "Shenzhen Homa",
    description: "Wireless dimmable controller",

    extend: [
        light(),
    ],
});
