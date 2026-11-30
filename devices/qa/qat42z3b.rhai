// QA QAT42Z3B — 3 channel scene switch
// Port of the zigbee-herdsman-converters definition (src/devices/qa.ts, "QAT42Z3B").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_pgxndxp4" },
    ],
    model: "QAT42Z3B",
    vendor: "QA",
    description: "3 channel scene switch",

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::switch_().with_endpoint("l3"),
        e::action(["scene_1", "scene_2", "scene_3"]),
        e::numeric("backlight_brightness", access::ALL).with_unit("%").with_description("Backlight brightness (0-99)").with_value_min(0).with_value_max(99),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [24, "state_l1", "onOff"],
            [25, "state_l2", "onOff"],
            [26, "state_l3", "onOff"],
            [5, "action", #{ static_value: "scene_1" }],
            [6, "action", #{ static_value: "scene_2" }],
            [7, "action", #{ static_value: "scene_3" }],
            [101, "backlight_brightness", "raw"],
        ]),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 1], ["l3", 1]] }),
    ],
});
