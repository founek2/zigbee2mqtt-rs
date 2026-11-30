// SMaBiT (Bitron Video) AV2010/18 — Wall-mount relay
// Port of the zigbee-herdsman-converters definition (src/devices/bitron.ts, "AV2010/18").

device(#{
    zigbee_model: ["AV2010/18", "902010/18"],
    model: "AV2010/18",
    vendor: "SMaBiT (Bitron Video)",
    description: "Wall-mount relay",

    extend: [
        on_off(),
    ],
});
