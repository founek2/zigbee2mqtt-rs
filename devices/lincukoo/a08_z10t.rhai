// Lincukoo A08-Z10T — Smart sound and flash siren
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "A08-Z10T").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_l4daccga" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_l4daccga" },
    ],
    model: "A08-Z10T",
    vendor: "Lincukoo",
    description: "Smart sound and flash siren",

    exposes: [
        e::enum_("alarm_state", access::STATE_SET, ["alarm_sound", "alarm_light", "alarm_sound_light", "normal"]).with_description("alarm status"),
        e::enum_("alarm_volume", access::STATE_SET, ["low", "middle", "high", "mute"]).with_description("alarm volume"),
        e::numeric("alarm_time", access::STATE_SET).with_unit("times").with_description("alarm times").with_value_min(0).with_value_max(100).with_value_step(1),
        e::binary("mute", access::STATE_SET, "ON", "OFF").with_description("mute"),
        e::enum_("alarm_ringtone", access::STATE_SET, ["ringtone_1", "ringtone_2", "ringtone_3", "ringtone_4", "ringtone_5", "ringtone_6", "ringtone_7", "ringtone_8", "ringtone_9", "ringtone_10", "ringtone_11", "ringtone_12", "ringtone_13", "ringtone_14", "ringtone_15", "ringtone_16", "ringtone_17", "ringtone_18", "ringtone_19", "ringtone_20", "ringtone_21", "ringtone_22", "ringtone_23", "ringtone_24", "ringtone_25", "ringtone_26", "ringtone_27"]).with_description("alarm ringtone"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "alarm_state", #{ lookup: #{ "alarm_sound": 0, "alarm_light": 1, "alarm_sound_light": 2, "normal": 3 } }],
            [5, "alarm_volume", #{ lookup: #{ "low": tuya::enum_(0), "middle": tuya::enum_(1), "high": tuya::enum_(2), "mute": tuya::enum_(3) } }],
            [7, "alarm_time", "raw"],
            [16, "mute", "onOff"],
            [21, "alarm_ringtone", #{ lookup: #{ "ringtone_1": tuya::enum_(0), "ringtone_2": tuya::enum_(1), "ringtone_3": tuya::enum_(2), "ringtone_4": tuya::enum_(3), "ringtone_5": tuya::enum_(4), "ringtone_6": tuya::enum_(5), "ringtone_7": tuya::enum_(6), "ringtone_8": tuya::enum_(7), "ringtone_9": tuya::enum_(8), "ringtone_10": tuya::enum_(9), "ringtone_11": tuya::enum_(10), "ringtone_12": tuya::enum_(11), "ringtone_13": tuya::enum_(12), "ringtone_14": tuya::enum_(13), "ringtone_15": tuya::enum_(14), "ringtone_16": tuya::enum_(15), "ringtone_17": tuya::enum_(16), "ringtone_18": tuya::enum_(17), "ringtone_19": tuya::enum_(18), "ringtone_20": tuya::enum_(19), "ringtone_21": tuya::enum_(20), "ringtone_22": tuya::enum_(21), "ringtone_23": tuya::enum_(22), "ringtone_24": tuya::enum_(23), "ringtone_25": tuya::enum_(24), "ringtone_26": tuya::enum_(25), "ringtone_27": tuya::enum_(26) } }],
        ]),
    ],
});
