// LivingWise LVS-ZB15R — Zigbee smart outlet
// Port of the zigbee-herdsman-converters definition (src/devices/livingwise.ts, "LVS-ZB15R").

device(#{
    zigbee_model: ["55e0fa5cdb144ba3a91aefb87c068cff"],
    model: "LVS-ZB15R",
    vendor: "LivingWise",
    description: "Zigbee smart outlet",

    extend: [
        on_off(),
    ],
});
