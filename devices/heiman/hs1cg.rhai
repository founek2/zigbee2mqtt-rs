// Heiman HS1CG — Smart combustible gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1CG").

device(#{
    zigbee_model: ["RH3070"],
    model: "HS1CG",
    vendor: "Heiman",
    description: "Smart combustible gas sensor",

    exposes: [
        e::gas(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_gas_alarm_1()],
});
