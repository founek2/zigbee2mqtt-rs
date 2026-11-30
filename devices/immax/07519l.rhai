// Immax 07519L — NEO Smart water leak sensor, Zigbee 3.0
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07519L").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_rhocfd6y" },
    ],
    model: "07519L",
    vendor: "Immax",
    description: "NEO Smart water leak sensor, Zigbee 3.0",

    exposes: [
        e::water_leak(),
        e::battery(),
        e::binary("silent_mode", access::STATE_SET, "ON", "OFF").with_description("Mute the buzzer on leak detection (does not mute ongoing alarm)").with_category("config"),
        e::enum_("ringtone", access::STATE_SET, ["tone_1", "tone_2", "tone_3"]).with_description("Selected buzzer ringtone for the alarm").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "water_leak", "trueFalse0"],
            [4, "battery", "raw"],
            [101, "silent_mode", "onOffEnumOn0"],
            [102, "ringtone", #{ lookup: #{ "tone_1": tuya::enum_(0), "tone_2": tuya::enum_(1), "tone_3": tuya::enum_(2) } }],
        ]),
    ],
});
