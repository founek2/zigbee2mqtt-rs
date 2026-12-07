// MakeGood MG-AU03 — Double GPO with light switch, energy monitoring and RGB backlights
// Port of the zigbee-herdsman-converters definition (src/devices/makegood.ts, "MG-AU03").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_4jvmbiph" },
    ],
    model: "MG-AU03",
    vendor: "MakeGood",
    description: "Double GPO with light switch, energy monitoring and RGB backlights",
    white_label: [
        #{ vendor: "Sparkelec", model: "SGPO2XTZ", description: "Double GPO with light switch, energy monitoring and RGB backlights", fingerprint: [#{ manufacturer_name: "_TZE200_4jvmbiph" }] },
    ],
    endpoints: #{ l1: 1, l2: 1, l3: 1 },
    multi_endpoint: true,
    multi_endpoint_skip: ["power", "current", "voltage", "energy", "all_on_off", "backlight_mode", "backlight_color", "child_lock"],

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l3"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l1"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l2"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l3"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l1"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l2"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l3"),
        e::binary("all_on_off", access::STATE_SET, "ON", "OFF").with_description("Turn all channels on or off simultaneously"),
        e::power(),
        e::current(),
        e::voltage(),
        e::energy(),
        e::binary("backlight_mode", access::STATE_SET, "ON", "OFF").with_description("Mode of the backlight").with_category("config"),
        e::composite("backlight_color", "backlight_color", access::STATE_SET).with_description("Backlight colour configuration, only meaningful when backlight mode is ON").with_category("config").with_feature(e::enum_("mode", access::STATE_SET, ["single", "multi"]).with_description("single: one colour per channel; multi: separate on and off colours per channel")).with_feature(e::composite("socket1", "socket1", access::STATE_SET).with_label("Socket 1").with_description("Socket 1 backlight settings").with_feature(e::numeric("on_brightness", access::STATE_SET).with_unit("%").with_description("Brightness while on").with_value_min(0).with_value_max(100).with_value_step(1)).with_feature(e::numeric("on_hue", access::STATE_SET).with_description("Hue while on: 0 red, 60 yellow, 120 green, 180 cyan, 240 blue, 270 purple, 300 magenta").with_value_min(0).with_value_max(359).with_value_step(1)).with_feature(e::numeric("on_saturation", access::STATE_SET).with_description("Saturation while on: 0 white, 1000 full colour").with_value_min(0).with_value_max(1000).with_value_step(1)).with_feature(e::numeric("off_brightness", access::STATE_SET).with_unit("%").with_description("Brightness while off — backlight mode ON only").with_value_min(0).with_value_max(100).with_value_step(1)).with_feature(e::numeric("off_hue", access::STATE_SET).with_description("Hue while off — multi mode only").with_value_min(0).with_value_max(359).with_value_step(1)).with_feature(e::numeric("off_saturation", access::STATE_SET).with_description("Saturation while off — multi mode only").with_value_min(0).with_value_max(1000).with_value_step(1))).with_feature(e::composite("socket2", "socket2", access::STATE_SET).with_label("Socket 2").with_description("Socket 2 backlight settings").with_feature(e::numeric("on_brightness", access::STATE_SET).with_unit("%").with_description("Brightness while on").with_value_min(0).with_value_max(100).with_value_step(1)).with_feature(e::numeric("on_hue", access::STATE_SET).with_description("Hue while on: 0 red, 60 yellow, 120 green, 180 cyan, 240 blue, 270 purple, 300 magenta").with_value_min(0).with_value_max(359).with_value_step(1)).with_feature(e::numeric("on_saturation", access::STATE_SET).with_description("Saturation while on: 0 white, 1000 full colour").with_value_min(0).with_value_max(1000).with_value_step(1)).with_feature(e::numeric("off_brightness", access::STATE_SET).with_unit("%").with_description("Brightness while off — backlight mode ON only").with_value_min(0).with_value_max(100).with_value_step(1)).with_feature(e::numeric("off_hue", access::STATE_SET).with_description("Hue while off — multi mode only").with_value_min(0).with_value_max(359).with_value_step(1)).with_feature(e::numeric("off_saturation", access::STATE_SET).with_description("Saturation while off — multi mode only").with_value_min(0).with_value_max(1000).with_value_step(1))).with_feature(e::composite("socket3", "socket3", access::STATE_SET).with_label("Socket 3").with_description("Socket 3 backlight settings").with_feature(e::numeric("on_brightness", access::STATE_SET).with_unit("%").with_description("Brightness while on").with_value_min(0).with_value_max(100).with_value_step(1)).with_feature(e::numeric("on_hue", access::STATE_SET).with_description("Hue while on: 0 red, 60 yellow, 120 green, 180 cyan, 240 blue, 270 purple, 300 magenta").with_value_min(0).with_value_max(359).with_value_step(1)).with_feature(e::numeric("on_saturation", access::STATE_SET).with_description("Saturation while on: 0 white, 1000 full colour").with_value_min(0).with_value_max(1000).with_value_step(1)).with_feature(e::numeric("off_brightness", access::STATE_SET).with_unit("%").with_description("Brightness while off — backlight mode ON only").with_value_min(0).with_value_max(100).with_value_step(1)).with_feature(e::numeric("off_hue", access::STATE_SET).with_description("Hue while off — multi mode only").with_value_min(0).with_value_max(359).with_value_step(1)).with_feature(e::numeric("off_saturation", access::STATE_SET).with_description("Saturation while off — multi mode only").with_value_min(0).with_value_max(1000).with_value_step(1))),
        e::child_lock().with_category("config"),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
            [3, "state_l3", "onOff"],
            [7, "countdown_l1", local::countdown()],
            [8, "countdown_l2", local::countdown()],
            [9, "countdown_l3", local::countdown()],
            [16, "backlight_mode", "onOff"],
            [20, "energy", local::energy()],
            [21, "current", "divideBy1000"],
            [22, "power", "divideBy10"],
            [23, "voltage", "divideBy10"],
            [29, "power_on_behavior_l1", "powerOnBehaviorEnum"],
            [30, "power_on_behavior_l2", "powerOnBehaviorEnum"],
            [31, "power_on_behavior_l3", "powerOnBehaviorEnum"],
            [101, "child_lock", "lockUnlock"],
            [107, "backlight_color", local::backlight_color(3)],
            [136, "all_on_off", "onOff"],
        ]),
    ],
});
