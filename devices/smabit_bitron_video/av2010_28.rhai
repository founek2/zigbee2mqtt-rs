// SMaBiT (Bitron Video) AV2010/28 — Wireless socket
// Port of the zigbee-herdsman-converters definition (src/devices/bitron.ts, "AV2010/28").

device(#{
    zigbee_model: ["AV2010/28", "902010/28"],
    model: "AV2010/28",
    vendor: "SMaBiT (Bitron Video)",
    description: "Wireless socket",

    extend: [
        on_off(),
    ],
});
