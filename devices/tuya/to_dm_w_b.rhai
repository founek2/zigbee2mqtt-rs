// Nova Digital TO-DM-W/B — Topazio 1 gang Zigbee dimmer switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TO-DM-W/B").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_5yah8qx4" },
    ],
    model: "TO-DM-W/B",
    vendor: "Nova Digital",
    description: "Topazio 1 gang Zigbee dimmer switch",

    exposes: [
        e::light().with_brightness(),
        e::numeric("brightness_min", access::STATE_SET).with_unit("%").with_description("Minimum brightness limit").with_value_min(1).with_value_max(100).with_value_step(1),
        e::numeric("brightness_max", access::STATE_SET).with_unit("%").with_description("Maximum brightness limit").with_value_min(1).with_value_max(100).with_value_step(1),
        e::enum_("light_type", access::STATE_SET, ["led", "incandescent", "halogen"]).with_description("Type of connected light load"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::enum_("indicator_mode", access::STATE_SET, ["none", "relay", "pos"]).with_description("Controls the indicator LED mode"),
        e::binary("backlight_switch", access::STATE_SET, "ON", "OFF").with_description("Turns the button backlight on or off"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Countdown timer").with_value_min(0).with_value_max(86400).with_value_step(1),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [1, "state", "onOff"],
            [2, "brightness", #{ from: |v, meta| math_round((max(10.0, min(1000.0, local::js_or(v, 10.0))) - 10.0) * 254.0 / 990.0), to: |v, meta| math_round(10.0 + max(0.0, min(254.0, local::js_or(v, 0.0))) * 990.0 / 254.0) }],
            [3, "brightness_min", #{ from: |v, meta| math_round(max(10.0, min(1000.0, local::js_or(v, 10.0))) / 10.0), to: |v, meta| math_round(max(1.0, min(100.0, local::js_or(v, 1.0))) * 10.0) }],
            [4, "light_type", #{ lookup: #{ "led": tuya::enum_(0), "incandescent": tuya::enum_(1), "halogen": tuya::enum_(2) } }],
            [5, "brightness_max", #{ from: |v, meta| math_round(max(10.0, min(1000.0, local::js_or(v, 10.0))) / 10.0), to: |v, meta| math_round(max(1.0, min(100.0, local::js_or(v, 1.0))) * 10.0) }],
            [6, "countdown", "raw"],
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
            [21, "indicator_mode", #{ lookup: #{ "none": tuya::enum_(0), "relay": tuya::enum_(1), "pos": tuya::enum_(2) } }],
            [26, "backlight_switch", "onOff"],
        ]),
    ],
});
