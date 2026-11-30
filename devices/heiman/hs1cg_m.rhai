// Heiman HS1CG-M — Combustible gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1CG-M").

device(#{
    zigbee_model: ["GASSensor-EN"],
    model: "HS1CG-M",
    vendor: "Heiman",
    description: "Combustible gas sensor",

    exposes: [
        e::gas(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_gas_alarm_1()],
});
