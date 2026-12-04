// Feibit SGA01ZB — Combustible gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "SGA01ZB").

device(#{
    zigbee_model: ["FNB56-GAS05FB1.4", "FNB56-GAS05FB1.8"],
    model: "SGA01ZB",
    vendor: "Feibit",
    description: "Combustible gas sensor",

    exposes: [
        e::gas(),
    ],

    from_zigbee: [fz::ias_gas_alarm_2()],
});
