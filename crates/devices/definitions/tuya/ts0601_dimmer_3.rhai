// Tuya TS0601_dimmer_3 — 3 gang smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_dimmer_3").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_vm1gyrso" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_1v1dxkck" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_znvwzxkq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_znvwzxkq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_vizxbhco" },
        // The IDs below are from ZHA (zhaquirks/tuya/ts0601_dimmer.py, zha-quirks 2.6.0), not in zigbee2mqtt.
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_8jwv5lbl" },
    ],
    model: "TS0601_dimmer_3",
    vendor: "Tuya",
    description: "3 gang smart dimmer",
    white_label: [
        #{ vendor: "Moes", model: "ZS-EUD_3gang" },
        #{ vendor: "Moes", model: "ZS-SR-EUD-3", description: "Star ring smart dimmer switch 3 gangs", fingerprint: [#{ manufacturer_name: "_TZE204_1v1dxkck" }] },
        #{ vendor: "Zemismart", model: "ZN2S-RS3E-DH", description: "3 gang dimmer", fingerprint: [#{ manufacturer_name: "_TZE204_znvwzxkq" }, #{ manufacturer_name: "_TZE284_znvwzxkq" }] },
    ],
    endpoints: #{ l1: 1, l2: 1, l3: 1 },
    multi_endpoint: true,

    exposes: [
        tuya::exposes::light_brightness_with_min_max().with_endpoint("l1"),
        tuya::exposes::light_brightness_with_min_max().with_endpoint("l2"),
        tuya::exposes::light_brightness_with_min_max().with_endpoint("l3"),
        tuya::exposes::countdown().with_endpoint("l1"),
        tuya::exposes::countdown().with_endpoint("l2"),
        tuya::exposes::countdown().with_endpoint("l3"),
        tuya::exposes::light_type().with_endpoint("l1"),
        tuya::exposes::light_type().with_endpoint("l2"),
        tuya::exposes::light_type().with_endpoint("l3"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        tuya::exposes::backlight_mode_off_normal_inverted().with_access(access::STATE_SET),
        e::enum_("backlight_color", access::ALL, ["red", "blue", "green", "white", "yellow", "magenta", "cyan", "warm_white"]).with_description("Backlight color"),
        e::numeric("backlight_brightness", access::ALL).with_unit("%").with_description("Backlight brightness").with_value_min(0).with_value_max(100).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [2, "brightness_l1", "scale0_254to0_1000"],
            [3, "min_brightness_l1", "scale0_254to0_1000"],
            [4, "light_type_l1", "lightType"],
            [5, "max_brightness_l1", "scale0_254to0_1000"],
            [6, "countdown_l1", "countdown"],
            [7, "state_l2", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [8, "brightness_l2", "scale0_254to0_1000"],
            [9, "min_brightness_l2", "scale0_254to0_1000"],
            [10, "light_type_l2", "lightType"],
            [11, "max_brightness_l2", "scale0_254to0_1000"],
            [12, "countdown_l2", "countdown"],
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
            [15, "state_l3", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [16, "brightness_l3", "scale0_254to0_1000"],
            [17, "min_brightness_l3", "scale0_254to0_1000"],
            [18, "light_type_l3", "lightType"],
            [19, "max_brightness_l3", "scale0_254to0_1000"],
            [20, "countdown_l3", "countdown"],
            [21, "backlight_mode", "backlightModeOffNormalInverted"],
            [101, "backlight_color", #{ lookup: #{ "red": tuya::enum_(0), "blue": tuya::enum_(1), "green": tuya::enum_(2), "white": tuya::enum_(3), "yellow": tuya::enum_(4), "magenta": tuya::enum_(5), "cyan": tuya::enum_(6), "warm_white": tuya::enum_(7) } }],
            [103, "backlight_brightness", "raw"],
        ]),
    ],
});
