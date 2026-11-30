// Heiman HS1CG_H — Smart combustible gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1CG_H").

device(#{
    zigbee_model: ["HY0022"],
    model: "HS1CG_H",
    vendor: "Heiman",
    description: "Smart combustible gas sensor",

    exposes: [
        e::gas(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_gas_alarm_1()],
});
