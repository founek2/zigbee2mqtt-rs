// SMaBiT (Bitron Video) AV2010/26 — Wireless socket with dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/bitron.ts, "AV2010/26").

device(#{
    zigbee_model: ["AV2010/26", "902010/26"],
    model: "AV2010/26",
    vendor: "SMaBiT (Bitron Video)",
    description: "Wireless socket with dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
