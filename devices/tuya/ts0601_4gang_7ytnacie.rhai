// Tuya TS0601_4gang_7ytnacie — Four gang smart switch with colored backlight modes
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_4gang_7ytnacie").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_7ytnacie" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_hewlydpz" },
    ],
    model: "TS0601_4gang_7ytnacie",
    vendor: "Tuya",
    description: "Four gang smart switch with colored backlight modes",
    multi_endpoint: true,

    exposes: [
        e::switch_().with_description("All switches").set_access("state", access::STATE_SET),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l3"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l4"),
        e::binary("backlight_switch", access::STATE_SET, "ON", "OFF").with_description("Backlight master switch"),
        e::numeric("backlight", access::STATE_SET).with_unit("%").with_description("Backlight brightness percentage").with_value_min(0).with_value_max(100),
        e::enum_("indicator_mode", access::STATE_SET, ["off", "on_off_status", "switch_position"]).with_description("LED indicator mode"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::binary("child_lock", access::STATE_SET, "ON", "OFF").with_description("Child lock"),
        e::enum_("on_color", access::STATE_SET, ["red", "blue", "green", "white", "yellow", "magenta", "cyan", "warm_white", "warm_yellow"]).with_description("ON color"),
        e::enum_("off_color", access::STATE_SET, ["red", "blue", "green", "white", "yellow", "magenta", "cyan", "warm_white", "warm_yellow"]).with_description("OFF color"),
        e::numeric("countdown_l1", access::STATE_SET).with_unit("s").with_description("Countdown for l1").with_value_min(0).with_value_max(86400),
        e::numeric("countdown_l2", access::STATE_SET).with_unit("s").with_description("Countdown for l2").with_value_min(0).with_value_max(86400),
        e::numeric("countdown_l3", access::STATE_SET).with_unit("s").with_description("Countdown for l3").with_value_min(0).with_value_max(86400),
        e::numeric("countdown_l4", access::STATE_SET).with_unit("s").with_description("Countdown for l4").with_value_min(0).with_value_max(86400),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [13, "state", "onOff"],
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
            [3, "state_l3", "onOff"],
            [4, "state_l4", "onOff"],
            [7, "countdown_l1", "countdown"],
            [8, "countdown_l2", "countdown"],
            [9, "countdown_l3", "countdown"],
            [10, "countdown_l4", "countdown"],
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
            [15, "indicator_mode", #{ lookup: #{ "off": tuya::enum_(0), "on_off_status": tuya::enum_(1), "switch_position": tuya::enum_(2) } }],
            [16, "backlight_switch", "onOff"],
            [101, "child_lock", "onOff"],
            [102, "backlight", "raw"],
            [103, "on_color", #{ lookup: #{ "red": tuya::enum_(0), "blue": tuya::enum_(1), "green": tuya::enum_(2), "white": tuya::enum_(3), "yellow": tuya::enum_(4), "magenta": tuya::enum_(5), "cyan": tuya::enum_(6), "warm_white": tuya::enum_(7), "warm_yellow": tuya::enum_(8) } }],
            [104, "off_color", #{ lookup: #{ "red": tuya::enum_(0), "blue": tuya::enum_(1), "green": tuya::enum_(2), "white": tuya::enum_(3), "yellow": tuya::enum_(4), "magenta": tuya::enum_(5), "cyan": tuya::enum_(6), "warm_white": tuya::enum_(7), "warm_yellow": tuya::enum_(8) } }],
        ]),
    ],
});
