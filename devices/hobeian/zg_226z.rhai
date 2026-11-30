// HOBEIAN ZG-226Z — Water leak alarm
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-226Z").

device(#{
    zigbee_model: ["ZG-226Z"],
    model: "ZG-226Z",
    vendor: "HOBEIAN",
    description: "Water leak alarm",

    exposes: [
        e::water_leak(),
        e::binary("alarm", access::STATE_SET, "ON", "OFF").with_description("Audible and visual alarm"),
        e::binary("muffling", access::STATE_SET, "ON", "OFF").with_description("Stop alarm"),
        e::numeric("alarm_time", access::STATE_SET).with_unit("s").with_description("Alarm sounding time").with_value_min(0).with_value_max(1800).with_value_step(1),
        e::enum_("alarm_volume", access::STATE_SET, ["low", "middle", "high", "mute"]).with_description("Alarm Volume"),
        e::enum_("alarm_ring", access::STATE_SET, ["mute", "beep", "music"]).with_description("Alarm Volume"),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "water_leak", "trueFalse0"],
            [101, "alarm", "onOff"],
            [7, "muffling", "onOff"],
            [4, "battery", "raw"],
            [102, "alarm_time", "raw"],
            [104, "alarm_volume", #{ lookup: #{ "low": tuya::enum_(0), "middle": tuya::enum_(1), "high": tuya::enum_(2), "mute": tuya::enum_(3) } }],
            [103, "alarm_ring", #{ lookup: #{ "mute": tuya::enum_(0), "beep": tuya::enum_(1), "music": tuya::enum_(2) } }],
        ]),
    ],
});
