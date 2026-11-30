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
        e::binary("self_test", access::STATE_SET, true, false).with_description("Indicates whether the device is being self-tested"),
        e::enum_("self_test_result", access::STATE, ["checking", "success", "failure", "others"]).with_description("Result of the self-test"),
        e::binary("fault_alarm", access::STATE, true, false).with_description("Indicates whether a fault was detected"),
        e::binary("silence", access::STATE_SET, true, false).with_description("Silence the alarm"),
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
