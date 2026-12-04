// Heiman HS1CG-E_3.0 — Combustible gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1CG-E_3.0").

device(#{
    zigbee_model: ["GASSensor-EFR-3.0", "GASSensor-EF-3.0"],
    model: "HS1CG-E_3.0",
    vendor: "Heiman",
    description: "Combustible gas sensor",

    exposes: [
        e::gas(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_gas_alarm_2()],
});
