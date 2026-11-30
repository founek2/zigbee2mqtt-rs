// Climax WLS-15ZBS — Water leakage sensor
// Port of the zigbee-herdsman-converters definition (src/devices/climax.ts, "WLS-15ZBS").

device(#{
    zigbee_model: ["WS15_00.00.00.10TC"],
    model: "WLS-15ZBS",
    vendor: "Climax",
    description: "Water leakage sensor",

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1(), fz::battery()],
});
