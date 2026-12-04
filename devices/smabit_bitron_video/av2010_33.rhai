// SMaBiT (Bitron Video) AV2010/33 — Vibration sensor
// Port of the zigbee-herdsman-converters definition (src/devices/bitron.ts, "AV2010/33").

device(#{
    zigbee_model: ["AV2010/33", "902010/33"],
    model: "AV2010/33",
    vendor: "SMaBiT (Bitron Video)",
    description: "Vibration sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_2()],
});
