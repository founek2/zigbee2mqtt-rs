// Schneider Electric CCT592011 — Wiser water leakage sensor
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "CCT592011").

device(#{
    zigbee_model: ["CCT592011_AS"],
    model: "CCT592011",
    vendor: "Schneider Electric",
    description: "Wiser water leakage sensor",
    ota: true,

    exposes: [
        e::battery_low(),
        e::water_leak(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1()],
});
