// NEO NAS-AB06B2 — Outdoor solar alarm
// Port of the zigbee-herdsman-converters definition (src/devices/neo.ts, "NAS-AB06B2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_nlrfgpny" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_nlrfgpny" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_nlrfgpny" },
    ],
    model: "NAS-AB06B2",
    vendor: "NEO",
    description: "Outdoor solar alarm",

    exposes: [
        e::enum_("alarm_state", access::STATE, ["alarm_sound", "alarm_light", "alarm_sound_light", "no_alarm"]).with_description("Alarm status"),
        e::binary("alarm_switch", access::STATE_SET, "ON", "OFF").with_description("Enable alarm"),
        e::binary("tamper_alarm_switch", access::STATE_SET, "ON", "OFF").with_description("Enable tamper alarm"),
        e::binary("tamper_alarm", access::STATE, "ON", "OFF").with_description("Indicates whether the device is tampered"),
        e::enum_("alarm_melody", access::STATE_SET, ["melody_1", "melody_2", "melody_3"]).with_description("Alarm sound effect"),
        e::enum_("alarm_mode", access::STATE_SET, ["alarm_sound", "alarm_light", "alarm_sound_light"]).with_description("Alarm mode"),
        e::numeric("alarm_time", access::STATE_SET).with_unit("min").with_description("Alarm duration in minutes").with_value_min(1).with_value_max(60).with_value_step(1),
        e::binary("charging", access::STATE, true, false).with_description("Charging status"),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "alarm_state", #{ lookup: #{ "alarm_sound": tuya::enum_(0), "alarm_light": tuya::enum_(1), "alarm_sound_light": tuya::enum_(2), "no_alarm": tuya::enum_(3) } }],
            [13, "alarm_switch", "onOff"],
            [101, "tamper_alarm_switch", "onOff"],
            [20, "tamper_alarm", "onOff"],
            [21, "alarm_melody", #{ lookup: #{ "melody_1": tuya::enum_(0), "melody_2": tuya::enum_(1), "melody_3": tuya::enum_(2) } }],
            [102, "alarm_mode", #{ lookup: #{ "alarm_sound": tuya::enum_(0), "alarm_light": tuya::enum_(1), "alarm_sound_light": tuya::enum_(2) } }],
            [7, "alarm_time", "raw"],
            [6, "charging", "raw"],
            [15, "battery", "raw"],
        ]),
    ],
});
