// SMaBiT (Bitron Video) AV2010/16 — Wall-mount relay with dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/bitron.ts, "AV2010/16").

device(#{
    zigbee_model: ["AV2010/16", "902010/16"],
    model: "AV2010/16",
    vendor: "SMaBiT (Bitron Video)",
    description: "Wall-mount relay with dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
