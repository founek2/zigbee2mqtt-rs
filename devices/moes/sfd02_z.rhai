// Moes SFD02-Z — Star feather smart dimmer switch
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "SFD02-Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_t88bjhfu" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_z98viqa6" },
    ],
    model: "SFD02-Z",
    vendor: "Moes",
    description: "Star feather smart dimmer switch",

    exposes: [
        e::light().with_brightness().with_min_brightness().with_max_brightness().set_access("state", access::STATE_SET).set_access("brightness", access::STATE_SET).set_access("min_brightness", access::STATE_SET).set_access("max_brightness", access::STATE_SET),
        e::enum_("light_type", access::STATE_SET, ["led", "incandescent", "halogen"]).with_description("Type of light attached to the device"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::enum_("backlight_mode", access::STATE_SET, ["off", "normal", "inverted"]).with_description("Mode of the backlight").with_category("config"),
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
