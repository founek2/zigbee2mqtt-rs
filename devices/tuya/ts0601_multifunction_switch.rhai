// Tuya TS0601_multifunction_switch — 1 gang touch panel switch with backlight color modes, child lock, timer, and brightness
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_multifunction_switch").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_7e6v8u9f" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_rzdkn5rx" },
    ],
    model: "TS0601_multifunction_switch",
    vendor: "Tuya",
    description: "1 gang touch panel switch with backlight color modes, child lock, timer, and brightness",
    white_label: [
        #{ vendor: "Zemismart", model: "ZNS-LRL2E", description: "30A immersion switch", fingerprint: [#{ manufacturer_name: "_TZE28C1000000_rzdkn5rx" }] },
    ],

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Countdown to turn off").with_value_min(0).with_value_max(86400),
        e::enum_("indicator_mode", access::ALL, ["none", "relay", "pos"]).with_description("Mode of the indicator light").with_category("config"),
        e::binary("backlight_mode", access::STATE_SET, "ON", "OFF").with_description("Backlight"),
        e::composite("inching", "inching", access::STATE_SET).with_description("Inching configuration").with_category("config").with_feature(e::binary("state", access::STATE_SET, "ON", "OFF").with_description("Whenever the device is switched ON, switch it OFF automatically after the configured delay")).with_feature(e::numeric("minutes", access::STATE_SET).with_unit("m").with_description("Minutes component of the delay duration").with_value_min(0).with_value_max(1440)).with_feature(e::numeric("seconds", access::STATE_SET).with_unit("s").with_description("Seconds component of the delay duration").with_value_min(0).with_value_max(59)),
        e::enum_("on_color", access::STATE_SET, ["red", "blue", "green", "white", "yellow", "magenta", "cyan"]).with_description("ON Color"),
        e::enum_("off_color", access::STATE_SET, ["red", "blue", "green", "white", "yellow", "magenta", "cyan"]).with_description("OFF Color"),
        e::numeric("backlight_brightness", access::STATE_SET).with_description("Backlight Brightness").with_value_min(0).with_value_max(100),
        e::binary("child_lock", access::STATE_SET, "ON", "OFF").with_description("Child Lock"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [7, "countdown", "countdown"],
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
            [15, "indicator_mode", #{ lookup: #{ "none": tuya::enum_(0), "relay": tuya::enum_(1), "pos": tuya::enum_(2) } }],
            [16, "backlight_mode", "onOff"],
            [19, "inching", "inchingSwitch2"],
            [101, "child_lock", "onOff"],
            [102, "backlight_brightness", "raw"],
            [103, "on_color", #{ lookup: #{ "red": tuya::enum_(0), "blue": tuya::enum_(1), "green": tuya::enum_(2), "white": tuya::enum_(3), "yellow": tuya::enum_(4), "magenta": tuya::enum_(5), "cyan": tuya::enum_(6) } }],
            [104, "off_color", #{ lookup: #{ "red": tuya::enum_(0), "blue": tuya::enum_(1), "green": tuya::enum_(2), "white": tuya::enum_(3), "yellow": tuya::enum_(4), "magenta": tuya::enum_(5), "cyan": tuya::enum_(6) } }],
        ]),
    ],
});
