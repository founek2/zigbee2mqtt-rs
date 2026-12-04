// Heiman HS1CG_M — Combustible gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1CG_M").

device(#{
    zigbee_model: ["GAS_V15"],
    model: "HS1CG_M",
    vendor: "Heiman",
    description: "Combustible gas sensor",

    exposes: [
        e::gas(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_gas_alarm_2()],
});
