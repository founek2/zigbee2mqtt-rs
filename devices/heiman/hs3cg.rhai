// Heiman HS3CG — Combustible gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS3CG").

device(#{
    zigbee_model: ["GASSensor-N", "GASSensor-N-3.0", "d90d7c61c44d468a8e906ca0841e0a0c"],
    model: "HS3CG",
    vendor: "Heiman",
    description: "Combustible gas sensor",

    exposes: [
        e::gas(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_gas_alarm_2()],
});
