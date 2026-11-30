// ZSVIOT PN6 — 6-way controller
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "PN6").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ncti2pro" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_l8xiyymq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_l8xiyymq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_zeldawjv" },
    ],
    model: "PN6",
    vendor: "ZSVIOT",
    description: "6-way controller",
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1, l5: 1, l6: 1, state: 1, l1_l2: 1, l3_l4: 1, l5_l6: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::enum_("switch_mode", access::STATE_SET, ["switch", "curtain"]).with_label("1-2 channels").with_description("Sets the mode of the switch to act as a switch or as a curtain controller").with_category("config").with_endpoint("l1_l2"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::enum_("switch_mode", access::STATE_SET, ["switch", "curtain"]).with_label("3-4 channels").with_description("Sets the mode of the switch to act as a switch or as a curtain controller").with_category("config").with_endpoint("l3_l4"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l3"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l4"),
        e::enum_("switch_mode", access::STATE_SET, ["switch", "curtain"]).with_label("5-6 channels").with_description("Sets the mode of the switch to act as a switch or as a curtain controller").with_category("config").with_endpoint("l5_l6"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l5"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l6"),
        e::enum_("switch_type", access::ALL, ["toggle", "state", "momentary"]).with_description("Type of the switch").with_category("config"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
            [3, "state_l3", "onOff"],
            [4, "state_l4", "onOff"],
            [5, "state_l5", "onOff"],
            [6, "state_l6", "onOff"],
            [13, "state", "onOff"],
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
            [107, "switch_type", "switchType"],
            [113, "switch_mode_l1_l2", "switchMode2"],
            [114, "switch_mode_l3_l4", "switchMode2"],
            [115, "switch_mode_l5_l6", "switchMode2"],
        ]),
    ],
});
