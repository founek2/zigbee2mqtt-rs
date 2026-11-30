// Sunricher SR-ZG9042MP — Zigbee three phase power meter
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9042MP").

device(#{
    zigbee_model: ["ZV9380A", "ZG9380A"],
    model: "SR-ZG9042MP",
    vendor: "Sunricher",
    description: "Zigbee three phase power meter",

    extend: [
        electricity_meter(),
    ],
});
