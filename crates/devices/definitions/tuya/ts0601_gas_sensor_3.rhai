// Tuya TS0601_gas_sensor_3 — Gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_gas_sensor_3").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_nus5kk3n" },
    ],
    model: "TS0601_gas_sensor_3",
    vendor: "Tuya",
    description: "Gas sensor",

    exposes: [
        e::gas(),
        tuya::exposes::self_test(),
        tuya::exposes::self_test_result(),
        tuya::exposes::fault_alarm(),
        tuya::exposes::silence(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "gas", "trueFalse0"],
            [9, "self_test_result", "selfTestResult"],
            [11, "fault_alarm", "trueFalse1"],
        ]),
    ],
});
