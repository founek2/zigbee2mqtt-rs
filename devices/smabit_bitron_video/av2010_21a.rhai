// SMaBiT (Bitron Video) AV2010/21A — Compact magnetic contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/bitron.ts, "AV2010/21A").

device(#{
    zigbee_model: ["AV2010/21A", "902010/21A"],
    model: "AV2010/21A",
    vendor: "SMaBiT (Bitron Video)",
    description: "Compact magnetic contact sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1()],
});
