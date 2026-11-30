// Moes ZC-HM — Carbon monoxide alarm
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZC-HM").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_hr0tdd47" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_rjxqso4a" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_rjxqso4a" },
        #{ model_id: "TS0601", manufacturer_name: "JM720ES-EF-3.0" },
    ],
    model: "ZC-HM",
    vendor: "Moes",
    description: "Carbon monoxide alarm",
    white_label: [
        #{ vendor: "Heiman", model: "HS-720ES", description: "Carbon monoxide alarm", fingerprint: [#{ manufacturer_name: "_TZE200_hr0tdd47" }] },
    ],

    exposes: [
        e::carbon_monoxide(),
        e::numeric("co", access::STATE).with_label("CO").with_unit("ppm").with_description("The measured CO (carbon monoxide) value"),
        e::enum_("self_test_result", access::STATE, ["checking", "success", "failure", "others"]).with_description("Result of the self-test"),
        e::battery(),
        e::binary("silence", access::STATE_SET, true, false).with_description("Silence the alarm"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "carbon_monoxide", "trueFalse0"],
            [2, "co", "raw"],
            [9, "self_test_result", "selfTestResult"],
            [15, "battery", "raw"],
            [16, "silence", "raw"],
        ]),
    ],
});
