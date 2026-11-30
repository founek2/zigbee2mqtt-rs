// Tuya YXZBSL — Smart siren
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "YXZBSL").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_k7mfgaen" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_fncxk3ob" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_fncxk3ob" },
    ],
    model: "YXZBSL",
    vendor: "Tuya",
    description: "Smart siren",

    exposes: [
        e::binary("alarm", access::STATE_SET, "ON", "OFF").with_description("Turn the light of the alarm ON/OFF"),
        e::enum_("type", access::STATE_SET, ["sound", "light", "sound+light", "normal"]).with_description("Alarm type"),
        e::enum_("volume", access::STATE_SET, ["mute", "low", "middle", "high"]).with_description("Volume of the alarm"),
        e::enum_("ringtone", access::STATE_SET, ["melody1", "melody2", "melody3", "melody4", "melody5", "melody6", "melody7", "melody8", "door", "water", "temperature", "entered", "left"]).with_description("Ringtone of the alarm"),
        e::enum_("power_type", access::STATE, ["battery", "cable"]).with_description("Power type"),
        e::numeric("duration", access::STATE_SET).with_unit("min").with_description("Duration of the alarm").with_value_min(1).with_value_max(60).with_value_step(1),
        e::enum_("battery_level", access::STATE, ["low", "middle", "high"]).with_description("Battery level state"),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "type", #{ lookup: #{ "sound": tuya::enum_(0), "light": tuya::enum_(1), "sound+light": tuya::enum_(2), "normal": tuya::enum_(3) } }],
            [5, "volume", #{ lookup: #{ "low": tuya::enum_(0), "middle": tuya::enum_(1), "high": tuya::enum_(2), "mute": tuya::enum_(3) } }],
            [6, "power_type", #{ lookup: #{ "cable": false, "battery": true } }],
            [7, "duration", "raw"],
            [13, "alarm", "onOff"],
            [14, "battery_level", #{ lookup: #{ "low": tuya::enum_(0), "middle": tuya::enum_(1), "high": tuya::enum_(2) } }],
            [15, "battery", "raw"],
            [21, "ringtone", #{ lookup: #{ "melody1": tuya::enum_(0), "melody2": tuya::enum_(1), "melody3": tuya::enum_(2), "melody4": tuya::enum_(3), "melody5": tuya::enum_(4), "melody6": tuya::enum_(5), "melody7": tuya::enum_(6), "melody8": tuya::enum_(7), "door": tuya::enum_(8), "water": tuya::enum_(9), "temperature": tuya::enum_(10), "entered": tuya::enum_(11), "left": tuya::enum_(12) } }],
        ]),
    ],
});
