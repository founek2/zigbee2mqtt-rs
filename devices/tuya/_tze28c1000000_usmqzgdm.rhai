// Tuya _TZE28C1000000_usmqzgdm — Human presence sensor 3-gang smart switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "_TZE28C1000000_usmqzgdm").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_usmqzgdm" },
    ],
    model: "_TZE28C1000000_usmqzgdm",
    vendor: "Tuya",
    description: "Human presence sensor 3-gang smart switch",

    exposes: [
        e::enum_("presence_state", access::STATE, ["none", "presence"]).with_description("Presence Status"),
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::switch_().with_endpoint("l3"),
        e::numeric("countdown_1", access::STATE_SET).with_unit("s").with_description("Switch 1 Countdown").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::numeric("countdown_2", access::STATE_SET).with_unit("s").with_description("Switch 2 Countdown").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::numeric("countdown_3", access::STATE_SET).with_unit("s").with_description("Switch 3 Countdown").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::enum_("relay_status", access::STATE_SET, ["off", "on", "memory"]).with_description("Power-on Status"),
        e::enum_("light_mode", access::STATE_SET, ["relay", "none", "pos"]).with_description("Indicator Light Status"),
        e::numeric("delays_time", access::STATE_SET).with_unit("s").with_description("Unoccupied Delay Time").with_value_min(3).with_value_max(3600).with_value_step(1),
        e::numeric("sensitivity", access::STATE_SET).with_description("Trigger Sensitivity").with_value_min(1).with_value_max(10).with_value_step(1),
        e::enum_("turn_on_light_for_person", access::STATE_SET, ["none", "all", "on_ch1", "on_ch2", "on_ch3", "on_1_2ch", "on_2_3ch", "on_1_3ch"]).with_description("Turn On Light When Human Detected"),
        e::enum_("turn_off_light_for_person", access::STATE_SET, ["none", "all", "off_ch1", "off_ch2", "off_ch3", "off_1_2ch", "off_2_3ch", "off_1_3ch"]).with_description("Turn Off Light When Human Not Detected"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
            [3, "state_l3", "onOff"],
            [7, "countdown_1", "raw"],
            [8, "countdown_2", "raw"],
            [9, "countdown_3", "raw"],
            [14, "relay_status", #{ lookup: #{ "off": tuya::enum_(0), "on": tuya::enum_(1), "memory": tuya::enum_(2) } }],
            [15, "light_mode", #{ lookup: #{ "relay": tuya::enum_(0), "none": tuya::enum_(1), "pos": tuya::enum_(2) } }],
            [101, "presence_state", #{ lookup: #{ "none": tuya::enum_(0), "presence": tuya::enum_(1) } }],
            [102, "delays_time", "raw"],
            [103, "turn_on_light_for_person", #{ lookup: #{ "none": tuya::enum_(0), "all": tuya::enum_(1), "on_ch1": tuya::enum_(2), "on_ch2": tuya::enum_(3), "on_ch3": tuya::enum_(4), "on_1_2ch": tuya::enum_(5), "on_2_3ch": tuya::enum_(6), "on_1_3ch": tuya::enum_(7) } }],
            [104, "sensitivity", "raw"],
            [105, "turn_off_light_for_person", #{ lookup: #{ "none": tuya::enum_(0), "all": tuya::enum_(1), "off_ch1": tuya::enum_(2), "off_ch2": tuya::enum_(3), "off_ch3": tuya::enum_(4), "off_1_2ch": tuya::enum_(5), "off_2_3ch": tuya::enum_(6), "off_1_3ch": tuya::enum_(7) } }],
        ]),
    ],
});
