// Nova Digital ZTS-8W-B — 8 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/nova_digital.ts, "ZTS-8W-B").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_nvxorhcj" },
    ],
    model: "ZTS-8W-B",
    vendor: "Nova Digital",
    description: "8 gang switch",
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1, l5: 1, l6: 1, l7: 1, l8: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::switch_().with_endpoint("l3"),
        e::switch_().with_endpoint("l4"),
        e::switch_().with_endpoint("l5"),
        e::switch_().with_endpoint("l6"),
        e::switch_().with_endpoint("l7"),
        e::switch_().with_endpoint("l8"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_description("Power On Behavior Status"),
        e::enum_("backlight_mode", access::STATE_SET, ["off", "relay", "position"]).with_description("Status indicator"),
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
            [101, "state_l7", "onOff"],
            [102, "state_l8", "onOff"],
            [14, "power_on_behavior", #{ lookup: #{ "off": tuya::enum_(0), "on": tuya::enum_(1), "previous": tuya::enum_(2) } }],
            [15, "backlight_mode", #{ lookup: #{ "off": tuya::enum_(0), "relay": tuya::enum_(1), "position": tuya::enum_(2) } }],
        ]),
    ],
});
