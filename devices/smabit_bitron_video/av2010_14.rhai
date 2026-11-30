// SMaBiT (Bitron Video) AV2010/14 — Curtain motion detector
// Port of the zigbee-herdsman-converters definition (src/devices/bitron.ts, "AV2010/14").

device(#{
    zigbee_model: ["AV2010/14", "902010/14"],
    model: "AV2010/14",
    vendor: "SMaBiT (Bitron Video)",
    description: "Curtain motion detector",

    exposes: [
        e::occupancy(),
        e::battery_low(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1_with_timeout()],
});
