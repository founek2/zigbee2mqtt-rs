// Jikaida JKD-839Z — Gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "JKD-839Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_mqij5jas" },
    ],
    model: "JKD-839Z",
    vendor: "Jikaida",
    description: "Gas sensor",

    exposes: [
        e::gas(),
        tuya::exposes::gas_value(),
        tuya::exposes::self_test_result(),
        tuya::exposes::silence(),
    ],

    extend: [
        tuya::base(#{ query_on_configure: true, query_on_device_announce: true }),
        tuya::datapoints([
            [1, "gas", "trueFalse0"],
            [2, "gas_value", "raw"],
            [9, "self_test_result", "selfTestResult"],
            [16, "silence", "raw"],
        ]),
    ],
});
