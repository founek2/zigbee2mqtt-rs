// QA QAT44Z6 — 6 channel scene switch
// Port of the zigbee-herdsman-converters definition (src/devices/qa.ts, "QAT44Z6").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_ms97nkyy" },
    ],
    model: "QAT44Z6",
    vendor: "QA",
    description: "6 channel scene switch",
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1, l5: 1, l6: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::switch_().with_endpoint("l3"),
        e::switch_().with_endpoint("l4"),
        e::switch_().with_endpoint("l5"),
        e::switch_().with_endpoint("l6"),
        e::action(["scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6"]),
        e::numeric("backlight_brightness", access::ALL).with_unit("%").with_description("Backlight brightness (0-99)").with_value_min(0).with_value_max(99),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [24, "state_l1", "onOff"],
            [25, "state_l2", "onOff"],
            [26, "state_l3", "onOff"],
            [27, "state_l4", "onOff"],
            [28, "state_l5", "onOff"],
            [29, "state_l6", "onOff"],
            [7, "action", #{ static_value: "scene_1" }],
            [8, "action", #{ static_value: "scene_2" }],
            [9, "action", #{ static_value: "scene_3" }],
            [10, "action", #{ static_value: "scene_4" }],
            [11, "action", #{ static_value: "scene_5" }],
            [12, "action", #{ static_value: "scene_6" }],
            [101, "backlight_brightness", "raw"],
        ]),
    ],
});
