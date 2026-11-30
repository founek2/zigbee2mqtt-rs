// Shenzhen Homa HLC610-Z — Wireless dimmable controller
// Port of the zigbee-herdsman-converters definition (src/devices/shenzhen_homa.ts, "HLC610-Z").

device(#{
    zigbee_model: ["HOMA1002", "HOMA1004", "HOMA0019", "HOMA0006", "HOMA000F", "019"],
    model: "HLC610-Z",
    vendor: "Shenzhen Homa",
    description: "Wireless dimmable controller",

    extend: [
        light(),
    ],
});
