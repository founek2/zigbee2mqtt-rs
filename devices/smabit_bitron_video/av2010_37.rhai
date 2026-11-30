// SMaBiT (Bitron Video) AV2010/37 — Water detector with siren
// Port of the zigbee-herdsman-converters definition (src/devices/bitron.ts, "AV2010/37").

device(#{
    zigbee_model: ["AV2010/37", "902010/37"],
    model: "AV2010/37",
    vendor: "SMaBiT (Bitron Video)",
    description: "Water detector with siren",

    exposes: [
        e::water_leak(),
        e::battery_low(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1()],
});
