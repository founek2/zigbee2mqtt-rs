// Manhot MH03-2Z-OLED — OLED Screen Switch 2 Gang
// Port of the zigbee-herdsman-converters definition (src/devices/manhot.ts, "MH03-2Z-OLED").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_dnhhp8ew" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_dnhhp8ew" },
    ],
    model: "MH03-2Z-OLED",
    vendor: "Manhot",
    description: "OLED Screen Switch 2 Gang",
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::numeric("countdown_1", access::STATE_SET).with_unit("s").with_description("Timer for switch 1").with_value_min(0).with_value_max(43200),
        e::numeric("countdown_2", access::STATE_SET).with_unit("s").with_description("Timer for switch 2").with_value_min(0).with_value_max(43200),
        e::binary("child_lock", access::STATE_SET, "ON", "OFF").with_description("Child lock"),
        e::binary("backlight_switch", access::STATE_SET, "ON", "OFF").with_description("Backlight switch"),
        e::numeric("backlight_lightness", access::STATE_SET).with_description("Backlight brightness %").with_value_min(1).with_value_max(100),
        e::numeric("displayoff_delay", access::STATE_SET).with_unit("s").with_description("Screen off delay").with_value_min(10).with_value_max(180),
        e::enum_("relay_status", access::STATE_SET, ["off", "on", "memory"]).with_description("Power-on state"),
        e::enum_("light_mode", access::STATE_SET, ["none", "relay", "pos"]).with_description("Indicator light state"),
        e::enum_("on_color", access::STATE_SET, ["red", "orange", "green", "cyan", "blue", "purple", "magenta", "cold_white", "warm_yellow"]).with_description("Light-on color"),
        e::enum_("off_color", access::STATE_SET, ["red", "orange", "green", "cyan", "blue", "purple", "magenta", "cold_white", "warm_yellow"]).with_description("Light-off color"),
        e::text("sw1_name", access::STATE_SET).with_description("Set switch 1 name"),
        e::text("sw2_name", access::STATE_SET).with_description("Set switch 2 name"),
        e::enum_("press_on_fun", access::STATE_SET, ["disable", "press_switch_1", "press_switch_2"]).with_description("Long press all on channel"),
        e::enum_("press_off_fun", access::STATE_SET, ["disable", "press_switch_1", "press_switch_2"]).with_description("Long press all off channel"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
            [7, "countdown_1", "raw"],
            [8, "countdown_2", "raw"],
            [14, "relay_status", #{ lookup: #{ "off": tuya::enum_(0), "on": tuya::enum_(1), "memory": tuya::enum_(2) } }],
            [15, "light_mode", #{ lookup: #{ "none": tuya::enum_(0), "relay": tuya::enum_(1), "pos": tuya::enum_(2) } }],
            [16, "backlight_switch", "onOff"],
            [101, "backlight_lightness", "raw"],
            [102, "on_color", #{ lookup: #{ "red": tuya::enum_(0), "orange": tuya::enum_(1), "green": tuya::enum_(2), "cyan": tuya::enum_(3), "blue": tuya::enum_(4), "purple": tuya::enum_(5), "magenta": tuya::enum_(6), "cold_white": tuya::enum_(7), "warm_yellow": tuya::enum_(8) } }],
            [103, "off_color", #{ lookup: #{ "red": tuya::enum_(0), "orange": tuya::enum_(1), "green": tuya::enum_(2), "cyan": tuya::enum_(3), "blue": tuya::enum_(4), "purple": tuya::enum_(5), "magenta": tuya::enum_(6), "cold_white": tuya::enum_(7), "warm_yellow": tuya::enum_(8) } }],
            [104, "displayoff_delay", "raw"],
            [105, "child_lock", "onOff"],
            [106, "sw1_name", "raw"],
            [107, "sw2_name", "raw"],
            [118, "press_on_fun", #{ lookup: #{ "disable": tuya::enum_(0), "press_switch_1": tuya::enum_(1), "press_switch_2": tuya::enum_(2) } }],
            [119, "press_off_fun", #{ lookup: #{ "disable": tuya::enum_(0), "press_switch_1": tuya::enum_(1), "press_switch_2": tuya::enum_(2) } }],
        ]),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 1]] }),
    ],
});
