// ADEO LDSENK10 — ENKI LEXMAN motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "LDSENK10").

device(#{
    zigbee_model: ["LDSENK10"],
    model: "LDSENK10",
    vendor: "ADEO",
    description: "ENKI LEXMAN motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1()],
});
