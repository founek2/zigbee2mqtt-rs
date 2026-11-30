// HOBEIAN ZG-302ZL — Motion sensing switch
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-302ZL").

device(#{
    zigbee_model: ["ZG-302ZL"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_khzbklyh" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_df04ghrb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_toeldckg" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_cqtamhh5" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_xlnzk169" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_llvwkkde" },
    ],
    model: "ZG-302ZL",
    vendor: "HOBEIAN",
    description: "Motion sensing switch",
    multi_endpoint: true,

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::binary("switch_1", access::STATE_SET, "ON", "OFF").with_description("Switch2"),
        e::binary("switch_2", access::STATE_SET, "ON", "OFF").with_description("Switch2"),
        e::binary("switch_3", access::STATE_SET, "ON", "OFF").with_description("Switch3"),
        e::numeric("sensitivity", access::STATE_SET).with_description("detection sensitivity").with_value_min(0).with_value_max(19).with_value_step(1),
        e::binary("backlight", access::STATE_SET, "ON", "OFF").with_description("backlight"),
        e::numeric("trigger_hold", access::STATE_SET).with_unit("s").with_description("Trigger hold(second)").with_value_min(5).with_value_max(28800).with_value_step(1),
        e::enum_("power_outage_memory", access::ALL, ["on", "off", "restore"]).with_description("Recover state after power outage").with_category("config"),
        e::enum_("auto_on", access::STATE_SET, ["off", "all", "ch1", "ch2", "ch3", "ch1_and_ch2", "ch2_and_ch3", "ch1_and_ch3"]).with_description("When somebody passes in front of their sensors, the lights turn"),
        e::enum_("auto_off", access::STATE_SET, ["off", "all", "ch1", "ch2", "ch3", "ch1_and_ch2", "ch2_and_ch3", "ch1_and_ch3"]).with_description("No one turns off the lights"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [101, "presence", "trueFalse1"],
            [102, "sensitivity", "raw"],
            [1, "switch_1", "onOff"],
            [2, "switch_2", "onOff"],
            [3, "switch_3", "onOff"],
            [16, "backlight", "onOff"],
            [103, "trigger_hold", "raw"],
            [14, "power_outage_memory", #{ lookup: #{ "off": tuya::enum_(0), "on": tuya::enum_(1), "restore": tuya::enum_(2) } }],
            [104, "auto_on", #{ lookup: #{ "off": tuya::enum_(0), "all": tuya::enum_(1), "ch1": tuya::enum_(1), "ch2": tuya::enum_(2), "ch3": tuya::enum_(3), "ch1_and_ch2": tuya::enum_(4), "ch2_and_ch3": tuya::enum_(5), "ch1_and_ch3": tuya::enum_(6) } }],
            [105, "auto_off", #{ lookup: #{ "off": tuya::enum_(0), "all": tuya::enum_(1), "ch1": tuya::enum_(1), "ch2": tuya::enum_(2), "ch3": tuya::enum_(3), "ch1_and_ch2": tuya::enum_(4), "ch2_and_ch3": tuya::enum_(5), "ch1_and_ch3": tuya::enum_(6) } }],
        ]),
    ],
});
