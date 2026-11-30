// Shenzhen Homa HLD812-Z-SC — Smart LED driver
// Port of the zigbee-herdsman-converters definition (src/devices/shenzhen_homa.ts, "HLD812-Z-SC").

device(#{
    zigbee_model: ["HOMA1008", "00A"],
    model: "HLD812-Z-SC",
    vendor: "Shenzhen Homa",
    description: "Smart LED driver",

    extend: [
        light(),
    ],
});
