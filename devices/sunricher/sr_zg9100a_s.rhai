// Sunricher SR-ZG9100A-S — Zigbee AC in wall switch single-line
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9100A-S").

device(#{
    zigbee_model: ["Micro Smart OnOff", "HK-SL-RELAY-A"],
    model: "SR-ZG9100A-S",
    vendor: "Sunricher",
    description: "Zigbee AC in wall switch single-line",

    extend: [
        on_off(),
    ],
});
