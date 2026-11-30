// Moes MG-BJQ002 — Plug-in smart siren alarm with RGB night light
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "MG-BJQ002").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE20C_tjz9ad5g" },
    ],
    model: "MG-BJQ002",
    vendor: "Moes",
    description: "Plug-in smart siren alarm with RGB night light",

    exposes: [
        e::enum_("alarm", access::STATE_SET, ["sound", "light", "sound_light", "off"]).with_description("Trigger the alarm (sound, light or both) for the configured duration, or stop it with 'off'"),
        e::numeric("duration", access::STATE_SET).with_unit("s").with_description("How long the alarm sounds for when triggered").with_value_min(1).with_value_max(1800).with_value_step(1),
        e::enum_("volume", access::STATE_SET, ["low", "medium", "high", "mute"]).with_description("Alarm volume"),
        e::enum_("ringtone", access::STATE_SET, ["ringtone 1", "ringtone 2", "ringtone 3", "ringtone 4", "ringtone 5", "ringtone 6", "ringtone 7", "ringtone 8", "ringtone 9", "ringtone 10", "ringtone 11", "ringtone 12", "ringtone 13", "ringtone 14", "ringtone 15", "ringtone 16", "ringtone 17", "ringtone 18", "ringtone 19", "ringtone 20", "ringtone 21", "ringtone 22", "ringtone 23", "ringtone 24", "ringtone 25", "ringtone 26", "ringtone 27", "ringtone 28", "ringtone 29", "ringtone 30", "ringtone 31", "ringtone 32"]).with_description("Alarm melody"),
        e::binary("night_light", access::STATE_SET, "ON", "OFF").with_description("Night light"),
        e::enum_("light_mode", access::STATE_SET, ["rainbow", "red_flash", "night_light"]).with_description("RGB light mode"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "alarm", #{ lookup: #{ "sound": tuya::enum_(0), "light": tuya::enum_(1), "sound_light": tuya::enum_(2), "off": tuya::enum_(3) } }],
            [5, "volume", #{ lookup: #{ "low": tuya::enum_(0), "medium": tuya::enum_(1), "high": tuya::enum_(2), "mute": tuya::enum_(3) } }],
            [7, "duration", "raw"],
            [21, "ringtone", #{ lookup: #{ "ringtone 1": tuya::enum_(0), "ringtone 2": tuya::enum_(1), "ringtone 3": tuya::enum_(2), "ringtone 4": tuya::enum_(3), "ringtone 5": tuya::enum_(4), "ringtone 6": tuya::enum_(5), "ringtone 7": tuya::enum_(6), "ringtone 8": tuya::enum_(7), "ringtone 9": tuya::enum_(8), "ringtone 10": tuya::enum_(9), "ringtone 11": tuya::enum_(10), "ringtone 12": tuya::enum_(11), "ringtone 13": tuya::enum_(12), "ringtone 14": tuya::enum_(13), "ringtone 15": tuya::enum_(14), "ringtone 16": tuya::enum_(15), "ringtone 17": tuya::enum_(16), "ringtone 18": tuya::enum_(17), "ringtone 19": tuya::enum_(18), "ringtone 20": tuya::enum_(19), "ringtone 21": tuya::enum_(20), "ringtone 22": tuya::enum_(21), "ringtone 23": tuya::enum_(22), "ringtone 24": tuya::enum_(23), "ringtone 25": tuya::enum_(24), "ringtone 26": tuya::enum_(25), "ringtone 27": tuya::enum_(26), "ringtone 28": tuya::enum_(27), "ringtone 29": tuya::enum_(28), "ringtone 30": tuya::enum_(29), "ringtone 31": tuya::enum_(30), "ringtone 32": tuya::enum_(31) } }],
            [22, "night_light", "onOff"],
            [23, "light_mode", #{ lookup: #{ "rainbow": tuya::enum_(0), "red_flash": tuya::enum_(1), "night_light": tuya::enum_(2) } }],
        ]),
    ],
});
