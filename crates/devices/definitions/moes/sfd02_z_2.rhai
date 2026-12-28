// Moes SFD02-Z_2 — Star feather smart dimmer switch
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "SFD02-Z_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_z98viqa6" },
    ],
    model: "SFD02-Z_2",
    vendor: "Moes",
    description: "Star feather smart dimmer switch",

    exposes: [
        tuya::exposes::light_brightness_with_min_max(),
        tuya::exposes::light_type(),
        tuya::exposes::countdown(),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::enum_("indicator_status", access::STATE_SET, ["none", "relay", "pos"]).with_description("Indicator status (none = off, relay = follows switch, pos = night location)"),
        e::binary("backlight_switch", access::STATE_SET, "ON", "OFF").with_description("Enable or disable switch backlight"),
        e::enum_("indicator_light_brightness", access::STATE_SET, ["0", "1", "2"]).with_description("Indicator light brightness level"),
        e::enum_("vibration_gear", access::STATE_SET, ["0", "1", "2", "3"]).with_description("Haptic feedback / vibration level"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [2, "brightness", "scale0_254to0_1000"],
            [3, "min_brightness", "scale0_254to0_1000"],
            [4, "light_type", "lightType"],
            [5, "max_brightness", "scale0_254to0_1000"],
            [6, "countdown", "countdown"],
            [14, "power_on_behavior", "powerOnBehavior"],
            [21, "indicator_status", #{ lookup: #{ "none": tuya::enum_(0), "relay": tuya::enum_(1), "pos": tuya::enum_(2) } }],
            [26, "backlight_switch", "onOff"],
            [101, "indicator_light_brightness", #{ lookup: #{ "0": tuya::enum_(0), "1": tuya::enum_(1), "2": tuya::enum_(2) } }],
            [102, "vibration_gear", #{ lookup: #{ "0": tuya::enum_(0), "1": tuya::enum_(1), "2": tuya::enum_(2), "3": tuya::enum_(3) } }],
        ]),
    ],
});
