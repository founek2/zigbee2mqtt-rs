// AVATTO ZDMS16-US-W2 — Zigbee 2 channels dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/avatto.ts, "ZDMS16-US-W2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_sdykkwsu" },
    ],
    model: "ZDMS16-US-W2",
    vendor: "AVATTO",
    description: "Zigbee 2 channels dimmer",
    endpoints: #{ l1: 1, l2: 1 },
    multi_endpoint: true,

    exposes: [
        tuya::exposes::light_brightness_with_min_max().with_endpoint("l1"),
        tuya::exposes::countdown().with_endpoint("l1"),
        tuya::exposes::switch_type().with_endpoint("l1"),
        tuya::exposes::light_brightness_with_min_max().with_endpoint("l2"),
        tuya::exposes::countdown().with_endpoint("l2"),
        tuya::exposes::switch_type().with_endpoint("l2"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [2, "brightness_l1", "scale0_254to0_1000"],
            [3, "min_brightness_l1", "scale0_254to0_1000"],
            [4, "switch_type_l1", #{ lookup: #{ "toggle": tuya::enum_(0), "state": tuya::enum_(1), "momentary": tuya::enum_(2) } }],
            [5, "max_brightness_l1", "scale0_254to0_1000"],
            [6, "countdown_l1", "countdown"],
            [7, "state_l2", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [8, "brightness_l2", "scale0_254to0_1000"],
            [9, "min_brightness_l2", "scale0_254to0_1000"],
            [10, "switch_type_l2", #{ lookup: #{ "toggle": tuya::enum_(0), "state": tuya::enum_(1), "momentary": tuya::enum_(2) } }],
            [11, "max_brightness_l2", "scale0_254to0_1000"],
            [12, "countdown_l2", "countdown"],
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
        ]),
    ],
});
