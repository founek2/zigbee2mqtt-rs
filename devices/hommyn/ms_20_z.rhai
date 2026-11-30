// Hommyn MS-20-Z — Occupancy sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hommyn.ts, "MS-20-Z").

device(#{
    zigbee_model: ["5e56b9c85b6e4fcaaaad3c1319e16c57"],
    model: "MS-20-Z",
    vendor: "Hommyn",
    description: "Occupancy sensor",

    exposes: [
        e::battery(),
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::battery(), fz::ias_occupancy_alarm_1_with_timeout()],
});
