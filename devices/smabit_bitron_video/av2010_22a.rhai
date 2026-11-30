// SMaBiT (Bitron Video) AV2010/22A — Design motion detector
// Port of the zigbee-herdsman-converters definition (src/devices/bitron.ts, "AV2010/22A").

device(#{
    zigbee_model: ["AV2010/22A", "902010/22A"],
    model: "AV2010/22A",
    vendor: "SMaBiT (Bitron Video)",
    description: "Design motion detector",

    exposes: [
        e::occupancy(),
        e::battery_low(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1_with_timeout()],
});
