// QA QADZ4DIN — 4 channel dimmer module
// Port of the zigbee-herdsman-converters definition (src/devices/qa.ts, "QADZ4DIN").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_nthhgkd6" },
    ],
    model: "QADZ4DIN",
    vendor: "QA",
    description: "4 channel dimmer module",
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1 },
    multi_endpoint: true,

    exposes: [
        e::light().with_brightness().with_min_brightness().set_access("state", access::STATE_SET).set_access("brightness", access::STATE_SET).with_endpoint("l1"),
        e::light().with_brightness().with_min_brightness().set_access("state", access::STATE_SET).set_access("brightness", access::STATE_SET).with_endpoint("l2"),
        e::light().with_brightness().with_min_brightness().set_access("state", access::STATE_SET).set_access("brightness", access::STATE_SET).with_endpoint("l3"),
        e::light().with_brightness().with_min_brightness().set_access("state", access::STATE_SET).set_access("brightness", access::STATE_SET).with_endpoint("l4"),
        e::enum_("switch_type", access::STATE_SET, ["momentary", "toggle"]).with_description("Type of the switch").with_category("config"),
        e::enum_("dimming_speed", access::STATE_SET, ["slow", "middle", "fast"]).with_description("Dimming speed").with_category("config"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [2, "brightness_l1", "scale0_254to0_1000"],
            [3, "min_brightness_l1", "scale0_254to0_1000"],
            [7, "state_l2", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [8, "brightness_l2", "scale0_254to0_1000"],
            [9, "min_brightness_l2", "scale0_254to0_1000"],
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
            [15, "state_l3", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [16, "brightness_l3", "scale0_254to0_1000"],
            [17, "min_brightness_l3", "scale0_254to0_1000"],
            [101, "state_l4", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [102, "brightness_l4", "scale0_254to0_1000"],
            [103, "min_brightness_l4", "scale0_254to0_1000"],
            [105, "dimming_speed", #{ lookup: #{ "slow": tuya::enum_(0), "middle": tuya::enum_(1), "fast": tuya::enum_(2) } }],
            [106, "switch_type", "switchType"],
        ]),
    ],
});
