// Climax CO-8ZBS — Smart carbon monoxide sensor
// Port of the zigbee-herdsman-converters definition (src/devices/climax.ts, "CO-8ZBS").

device(#{
    zigbee_model: ["CO_00.00.00.15TC", "CO_00.00.00.22TC"],
    model: "CO-8ZBS",
    vendor: "Climax",
    description: "Smart carbon monoxide sensor",

    exposes: [
        e::carbon_monoxide(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_carbon_monoxide_alarm_1(), fz::battery()],
});
