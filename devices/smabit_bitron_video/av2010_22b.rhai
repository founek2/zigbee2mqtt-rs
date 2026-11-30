// SMaBiT (Bitron Video) AV2010/22B — Outdoor motion detector
// Port of the zigbee-herdsman-converters definition (src/devices/bitron.ts, "AV2010/22B").

device(#{
    zigbee_model: ["AV2010/22B", "902010/22B"],
    model: "AV2010/22B",
    vendor: "SMaBiT (Bitron Video)",
    description: "Outdoor motion detector",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1_with_timeout()],
});
