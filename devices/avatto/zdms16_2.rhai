// AVATTO ZDMS16-2 — Zigbee Module 2 channels Dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/avatto.ts, "ZDMS16-2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_o9gyszw2" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_jtbgusdc" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_jtbgusdc" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_fjms2pi9" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_fjms2pi9" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_jtbgusdc" },
    ],
    model: "ZDMS16-2",
    vendor: "AVATTO",
    description: "Zigbee Module 2 channels Dimmer",
    endpoints: #{ l1: 1, l2: 1 },
    multi_endpoint: true,

    exposes: [
        e::light().with_brightness().with_min_brightness().with_max_brightness().set_access("state", access::STATE_SET).set_access("brightness", access::STATE_SET).set_access("min_brightness", access::STATE_SET).set_access("max_brightness", access::STATE_SET).with_endpoint("l1"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l1"),
        e::enum_("switch_type", access::ALL, ["toggle", "state", "momentary"]).with_description("Type of the switch").with_category("config").with_endpoint("l1"),
        e::light().with_brightness().with_min_brightness().with_max_brightness().set_access("state", access::STATE_SET).set_access("brightness", access::STATE_SET).set_access("min_brightness", access::STATE_SET).set_access("max_brightness", access::STATE_SET).with_endpoint("l2"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l2"),
        e::enum_("switch_type", access::ALL, ["toggle", "state", "momentary"]).with_description("Type of the switch").with_category("config").with_endpoint("l2"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [2, "brightness_l1", "scale0_254to0_1000"],
            [3, "min_brightness_l1", "scale0_254to0_1000"],
            [4, "switch_type_l1", "switchType2"],
            [5, "max_brightness_l1", "scale0_254to0_1000"],
            [6, "countdown_l1", "countdown"],
            [7, "state_l2", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [8, "brightness_l2", "scale0_254to0_1000"],
            [9, "min_brightness_l2", "scale0_254to0_1000"],
            [10, "switch_type_l2", "switchType2"],
            [11, "max_brightness_l2", "scale0_254to0_1000"],
            [12, "countdown_l2", "countdown"],
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
        ]),
    ],
});
