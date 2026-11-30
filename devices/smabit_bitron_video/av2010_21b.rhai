// SMaBiT (Bitron Video) AV2010/21B — Magnetic contact sensor with additional input for wired sensors
// Port of the zigbee-herdsman-converters definition (src/devices/bitron.ts, "AV2010/21B").

device(#{
    zigbee_model: ["AV2010/21B", "902010/21B"],
    model: "AV2010/21B",
    vendor: "SMaBiT (Bitron Video)",
    description: "Magnetic contact sensor with additional input for wired sensors",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1()],
});
