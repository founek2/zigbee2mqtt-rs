// Immax 07505L — Neo smart keypad
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07505L").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_n9clpsht" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_nyvavzbj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_moycceze" },
    ],
    model: "07505L",
    vendor: "Immax",
    description: "Neo smart keypad",

    exposes: [
        e::action(["disarm", "arm_home", "arm_away", "sos"]),
        e::battery(),
        e::tamper(),
        e::text("admin_code", access::STATE).with_description("Admin code"),
        e::text("last_added_user_code", access::STATE).with_description("Last Added User code"),
        e::numeric("arm_delay_time", access::STATE_SET).with_description("Arm Delay Time").with_value_min(0).with_value_max(180),
        e::binary("beep_sound_enabled", access::STATE_SET, "ON", "OFF").with_description("Beep Sound Enabled"),
        e::binary("quick_home_enabled", access::STATE_SET, "ON", "OFF").with_description("Quick Home Enabled"),
        e::binary("quick_disarm_enabled", access::STATE_SET, "ON", "OFF").with_description("Quick Disarm Enabled"),
        e::binary("quick_arm_enabled", access::STATE_SET, "ON", "OFF").with_description("Quick Arm Enabled"),
        e::binary("arm_delay_beep_sound", access::STATE_SET, "ON", "OFF").with_description("Arm Delay Beep Sound"),
        e::text("user_id", access::STATE).with_description("Last Used User ID"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [3, "battery", "raw"],
            [24, "tamper", "trueFalse1"],
            [26, "action", #{ static_value: "disarm" }],
            [27, "action", #{ static_value: "arm_away" }],
            [28, "action", #{ static_value: "arm_home" }],
            [29, "action", #{ static_value: "sos" }],
            [108, "admin_code", "raw"],
            [109, "last_added_user_code", "raw"],
            [103, "arm_delay_time", "raw"],
            [104, "beep_sound_enabled", "onOff"],
            [105, "quick_home_enabled", "onOff"],
            [106, "quick_disarm_enabled", "onOff"],
            [107, "quick_arm_enabled", "onOff"],
            [111, "arm_delay_beep_sound", "onOff"],
            [112, "user_id", "raw"],
        ]),
    ],
});
