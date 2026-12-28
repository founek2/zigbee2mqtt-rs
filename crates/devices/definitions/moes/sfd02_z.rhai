// Moes SFD02-Z — Star feather smart dimmer switch
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "SFD02-Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_t88bjhfu" },
    ],
    model: "SFD02-Z",
    vendor: "Moes",
    description: "Star feather smart dimmer switch",

    exposes: [
        tuya::exposes::light_brightness_with_min_max(),
        tuya::exposes::light_type(),
        tuya::exposes::countdown(),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        tuya::exposes::backlight_mode_off_normal_inverted().with_access(access::STATE_SET),
        e::enum_("induction_mode", access::ALL, ["ON", "OFF"]).with_description("Induction mode"),
        e::enum_("indicator_status", access::ALL, ["off", "relay", "invert"]).with_description("Indicator status"),
        e::enum_("vibration_mode", access::ALL, ["Gear 0", "Gear 1", "Gear 2", "Gear 3"]).with_description("Vibration"),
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
            [21, "backlight_mode", "backlightModeOffNormalInverted"],
            [26, "induction_mode", "onOff"],
            [101, "indicator_status", #{ lookup: #{ "off": tuya::enum_(0), "relay": tuya::enum_(1), "invert": tuya::enum_(2) } }],
            [102, "vibration_mode", #{ lookup: #{ "Gear 0": tuya::enum_(0), "Gear 1": tuya::enum_(1), "Gear 2": tuya::enum_(2), "Gear 3": tuya::enum_(3) } }],
        ]),
    ],
});
