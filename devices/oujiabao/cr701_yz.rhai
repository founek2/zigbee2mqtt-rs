// Oujiabao CR701-YZ — Gas and carbon monoxide alarm
// Port of the zigbee-herdsman-converters definition (src/devices/oujiabao.ts, "CR701-YZ").

device(#{
    zigbee_model: ["OJB-CR701-YZ"],
    model: "CR701-YZ",
    vendor: "Oujiabao",
    description: "Gas and carbon monoxide alarm",

    exposes: [
        e::gas(),
        e::carbon_monoxide(),
        e::tamper(),
        e::battery_low(),
    ],

    from_zigbee: [fz::ias_carbon_monoxide_alarm_1_gas_alarm_2()],
});
