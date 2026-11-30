// HOBEIAN ZG-229Z — Smart light & sound siren
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-229Z").

device(#{
    zigbee_model: ["ZG-229Z"],
    model: "ZG-229Z",
    vendor: "HOBEIAN",
    description: "Smart light & sound siren",

    exposes: [
        e::enum_("alarm", access::STATE_SET, ["alarm_sound", "alarm_light", "alarm_sound_light", "normal"]).with_description("Initiatively trigger an alarm"),
        e::binary("doorbell", access::STATE_SET, "ON", "OFF").with_description("Doorbell"),
        e::binary("muffling", access::STATE_SET, "ON", "OFF").with_description("Stop alarm"),
        e::numeric("alarm_time", access::STATE_SET).with_unit("s").with_description("Alarm sounding time").with_value_min(0).with_value_max(1800).with_value_step(1),
        e::enum_("alarm_volume", access::STATE_SET, ["low", "middle", "high", "mute"]).with_description("Alarm volume"),
        e::enum_("doorbell_volume", access::STATE_SET, ["low", "middle", "high", "mute"]).with_description("Doorbell volume"),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "alarm", #{ lookup: #{ "alarm_sound": tuya::enum_(0), "alarm_light": tuya::enum_(1), "alarm_sound_light": tuya::enum_(2), "normal": tuya::enum_(3) } }],
            [102, "doorbell", "onOff"],
            [16, "muffling", "onOff"],
            [15, "battery", "raw"],
            [7, "alarm_time", "raw"],
            [5, "alarm_volume", #{ lookup: #{ "low": tuya::enum_(0), "middle": tuya::enum_(1), "high": tuya::enum_(2), "mute": tuya::enum_(3) } }],
            [101, "doorbell_volume", #{ lookup: #{ "low": tuya::enum_(0), "middle": tuya::enum_(1), "high": tuya::enum_(2), "mute": tuya::enum_(3) } }],
        ]),
    ],
});
