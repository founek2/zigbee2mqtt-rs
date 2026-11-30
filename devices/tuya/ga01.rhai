// Meian GA01 — Gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "GA01").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ioxkjvuz" },
    ],
    model: "GA01",
    vendor: "Meian",
    description: "Gas sensor",

    exposes: [
        e::gas(),
        e::enum_("self_test_result", access::STATE, ["checking", "success", "failure", "others"]).with_description("Result of the self-test"),
        e::binary("preheat", access::STATE, true, false).with_description("Indicates sensor preheat is active"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "gas", "trueFalse0"],
            [9, "self_test_result", "selfTestResult"],
            [16, "preheat", "raw"],
        ]),
    ],
});
