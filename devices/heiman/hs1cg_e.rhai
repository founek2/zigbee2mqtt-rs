// Heiman HS1CG-E — Combustible gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1CG-E").

device(#{
    zigbee_model: ["GASSensor-EM", "358e4e3e03c644709905034dae81433e"],
    model: "HS1CG-E",
    vendor: "Heiman",
    description: "Combustible gas sensor",
    white_label: [
        #{ vendor: "Piri", model: "HSIO18008" },
    ],

    exposes: [
        e::gas(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_gas_alarm_1()],
});
