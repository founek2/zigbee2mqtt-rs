// Tuya TS0601_knob_dimmer_switch — Dimmer knob with two lights
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_knob_dimmer_switch").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_tgeqdjgk" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_tgeqdjgk" },
    ],
    model: "TS0601_knob_dimmer_switch",
    vendor: "Tuya",
    description: "Dimmer knob with two lights",
    endpoints: #{ "default": 1, l1: 1, l2: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_(),
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::enum_("switch_mode", access::STATE_SET, ["switch", "scene"]).with_description("Sets the mode of the switch to act as a switch or as a scene").with_category("config").with_endpoint("l1"),
        e::enum_("switch_mode", access::STATE_SET, ["switch", "scene"]).with_description("Sets the mode of the switch to act as a switch or as a scene").with_category("config").with_endpoint("l2"),
        e::light().with_brightness().with_color_temp([154, 370]).with_color_temp_startup([154, 370]),
        e::enum_("adjustment_mode", access::ALL, ["brightness", "color_temp"]).with_description("Adjustment mode"),
        e::enum_("power_on_behavior", access::ALL, ["off", "on", "previous"]).with_description("Power on behavior state").with_category("config"),
        e::action(["button_1", "button_2"]),
        e::enum_("mode", access::ALL, ["knob", "scene"]).with_description("Mode"),
        e::numeric("group_id", access::SET).with_description("Group ID to bind to.").with_value_min(1).with_value_max(10000),
    ],
    to_zigbee: [local::tz_miboxer_group()],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [102, "state", "onOff"],
            [121, "state_l1", "onOff"],
            [122, "state_l2", "onOff"],
            [131, "switch_mode_l1", "switchMode"],
            [132, "switch_mode_l2", "switchMode"],
            [103, "brightness", #{ scale: [0, 254, 0, 1000] }],
            [107, "color_temp", #{ scale: [154, 370, 0, 1000] }],
            [105, "adjustment_mode", #{ lookup: #{ "brightness": tuya::enum_(0), "color_temp": tuya::enum_(1) } }],
            [106, "power_on_behavior", "powerOnBehavior"],
            [111, "action", #{ lookup: #{ "button_1": tuya::enum_(0) } }],
            [112, "action", #{ lookup: #{ "button_2": tuya::enum_(0) } }],
            [141, "mode", #{ lookup: #{ "knob": tuya::enum_(0), "scene": tuya::enum_(1) } }],
        ]),
    ],

    configure: [
        zcl::command("genBasic", "tuyaSetup", #{  }, #{ disable_default_response: true, endpoint: 1 }),
    ],
});
