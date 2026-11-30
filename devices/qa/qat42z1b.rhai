// QA QAT42Z1B — 1 channel scene switch
// Port of the zigbee-herdsman-converters definition (src/devices/qa.ts, "QAT42Z1B").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_nzns7udm" },
    ],
    model: "QAT42Z1B",
    vendor: "QA",
    description: "1 channel scene switch",

    exposes: [
        e::switch_(),
        e::action(["scene_1"]),
        e::numeric("backlight_brightness", access::ALL).with_unit("%").with_description("Backlight brightness (0-99)").with_value_min(0).with_value_max(99),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [24, "state", "onOff"],
            [5, "action", #{ static_value: "scene_1" }],
            [101, "backlight_brightness", "raw"],
        ]),
    ],
});
