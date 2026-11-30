// HOBEIAN ZG-302ZM — Motion sensing switch
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-302ZM").

device(#{
    zigbee_model: ["ZG-302ZM"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_kccdzaeo" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_s7rsrtbg" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_tmszbtzq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_bfmfhxra" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ahpcyzth" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_kijxnb8q" },
    ],
    model: "ZG-302ZM",
    vendor: "HOBEIAN",
    description: "Motion sensing switch",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::binary("switch1", access::STATE_SET, "ON", "OFF").with_description("Switch1"),
        e::binary("switch2", access::STATE_SET, "ON", "OFF").with_description("Switch2"),
        e::binary("switch3", access::STATE_SET, "ON", "OFF").with_description("Switch3"),
        e::numeric("distance", access::STATE_SET).with_unit("m").with_description("detection distance").with_value_min(0).with_value_max(6).with_value_step(0.1),
        e::numeric("sensitivity", access::STATE_SET).with_description("detection sensitivity").with_value_min(0).with_value_max(19).with_value_step(1),
        e::binary("backlight", access::STATE_SET, "ON", "OFF").with_description("backlight"),
        e::numeric("trigger_hold", access::STATE_SET).with_unit("s").with_description("Trigger hold(second)").with_value_min(5).with_value_max(28800).with_value_step(1),
        e::enum_("power_outage_memory", access::ALL, ["on", "off", "restore"]).with_description("Recover state after power outage").with_category("config"),
        e::enum_("auto_on", access::STATE_SET, ["off", "all", "ch1", "ch2", "ch3", "ch1_2", "ch2_3", "ch1_3"]).with_description("Someone turn on the light"),
        e::enum_("auto_off", access::STATE_SET, ["off", "all", "ch1", "ch2", "ch3", "ch1_2", "ch2_3", "ch1_3"]).with_description("No one turns off the lights"),
        e::enum_("trigger_switch", access::STATE_SET, ["ch1", "ch2", "ch3"]).with_description("Switch state reversal"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [2, "sensitivity", "raw"],
            [4, "distance", "divideBy100"],
            [101, "switch1", "onOff"],
            [102, "switch2", "onOff"],
            [103, "switch3", "onOff"],
            [111, "backlight", "onOff"],
            [114, "trigger_hold", "raw"],
            [112, "power_outage_memory", #{ lookup: #{ "off": tuya::enum_(0), "on": tuya::enum_(1), "restore": tuya::enum_(2) } }],
            [113, "auto_on", #{ lookup: #{ "off": tuya::enum_(0), "all": tuya::enum_(1), "ch1": tuya::enum_(2), "ch2": tuya::enum_(3), "ch3": tuya::enum_(4), "ch1_2": tuya::enum_(5), "ch2_3": tuya::enum_(6), "ch1_3": tuya::enum_(7) } }],
            [115, "auto_off", #{ lookup: #{ "off": tuya::enum_(0), "all": tuya::enum_(1), "ch1": tuya::enum_(2), "ch2": tuya::enum_(3), "ch3": tuya::enum_(4), "ch1_2": tuya::enum_(5), "ch2_3": tuya::enum_(6), "ch1_3": tuya::enum_(7) } }],
            [108, "trigger_switch", #{ lookup: #{ "ch1": tuya::enum_(0), "ch2": tuya::enum_(1), "ch3": tuya::enum_(2) } }],
        ]),
    ],
});
