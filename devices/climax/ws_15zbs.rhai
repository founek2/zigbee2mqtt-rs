// Climax WS-15ZBS — Water leak sensor
// Port of the zigbee-herdsman-converters definition (src/devices/climax.ts, "WS-15ZBS").

device(#{
    zigbee_model: ["WS15_00.00.00.14TC"],
    model: "WS-15ZBS",
    vendor: "Climax",
    description: "Water leak sensor",

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1()],
});
