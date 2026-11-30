// HOBEIAN ZG-228Z — Vibration alarm
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-228Z").

device(#{
    zigbee_model: ["ZG-228Z"],
    model: "ZG-228Z",
    vendor: "HOBEIAN",
    description: "Vibration alarm",

    exposes: [
        e::binary("vibration", access::STATE, true, false).with_description("Indicates whether the device detected vibration"),
        e::enum_("vibration_siren", access::STATE_SET, ["OFF", "ON"]).with_description("Vibration"),
        e::enum_("alarm", access::STATE_SET, ["beep", "ring", "stop"]).with_description("Initiatively trigger an alarm"),
        e::binary("muffling", access::STATE_SET, "ON", "OFF").with_description("Stop alarm"),
        e::numeric("alarm_time", access::STATE_SET).with_unit("s").with_description("Alarm sounding time").with_value_min(0).with_value_max(1800).with_value_step(1),
        e::enum_("alarm_volume", access::STATE_SET, ["low", "middle", "high", "mute"]).with_description("Alarm volume"),
        e::enum_("alarm_ring", access::STATE_SET, ["mute", "beep", "music"]).with_description("Alarm ring"),
        e::numeric("sensitivity", access::STATE_SET).with_description("The larger the value, the more sensitive it is (refresh and update only while active)").with_value_min(1).with_value_max(50).with_value_step(1),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "vibration", "trueFalse1"],
            [101, "vibration_siren", #{ lookup: #{ "OFF": tuya::enum_(0), "ON": tuya::enum_(1) } }],
            [105, "alarm", #{ lookup: #{ "beep": tuya::enum_(0), "ring": tuya::enum_(1), "stop": tuya::enum_(2) } }],
            [102, "muffling", "onOff"],
            [4, "battery", "raw"],
            [106, "alarm_time", "raw"],
            [6, "sensitivity", "raw"],
            [103, "alarm_volume", #{ lookup: #{ "low": tuya::enum_(0), "middle": tuya::enum_(1), "high": tuya::enum_(2), "mute": tuya::enum_(3) } }],
            [104, "alarm_ring", #{ lookup: #{ "mute": tuya::enum_(0), "beep": tuya::enum_(1), "music": tuya::enum_(2) } }],
        ]),
    ],
});
