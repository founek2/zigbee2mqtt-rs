// iHORN LH-32ZB — Temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/ihorn.ts, "LH-32ZB").

device(#{
    zigbee_model: ["113D"],
    model: "LH-32ZB",
    vendor: "iHORN",
    description: "Temperature & humidity sensor",

    exposes: [
        e::humidity(),
        e::temperature(),
        e::battery(),
    ],

    from_zigbee: [fz::humidity(), fz::temperature(), fz::battery()],
});
