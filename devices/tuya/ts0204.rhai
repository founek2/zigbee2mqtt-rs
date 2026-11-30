// Tuya TS0204 — Gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0204").

device(#{
    zigbee_model: ["TS0204"],
    model: "TS0204",
    vendor: "Tuya",
    description: "Gas sensor",
    white_label: [
        #{ vendor: "Tesla Smart", model: "TSL-SEN-GAS" },
    ],

    exposes: [
        e::gas(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_gas_alarm_1()],
});
