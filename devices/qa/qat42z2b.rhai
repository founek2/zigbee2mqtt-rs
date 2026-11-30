// QA QAT42Z2B — 2 channel scene switch
// Port of the zigbee-herdsman-converters definition (src/devices/qa.ts, "QAT42Z2B").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_1aqlsquf" },
    ],
    model: "QAT42Z2B",
    vendor: "QA",
    description: "2 channel scene switch",

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::action(["scene_1", "scene_2"]),
        e::numeric("backlight_brightness", access::ALL).with_unit("%").with_description("Backlight brightness (0-99)").with_value_min(0).with_value_max(99),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [24, "state_l1", "onOff"],
            [25, "state_l2", "onOff"],
            [5, "action", #{ static_value: "scene_1" }],
            [6, "action", #{ static_value: "scene_2" }],
            [101, "backlight_brightness", "raw"],
        ]),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 1]] }),
    ],
});
