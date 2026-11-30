// ZYXH TS0601_switch_12 — 12 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_switch_12").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_dqolcpcp" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_dqolcpcp" },
    ],
    model: "TS0601_switch_12",
    vendor: "ZYXH",
    description: "12 gang switch",
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1, l5: 1, l6: 1, l7: 1, l8: 1, l9: 1, l10: 1, l11: 1, l12: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l3"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l4"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l5"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l6"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l7"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l8"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l9"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l10"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l11"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l12"),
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
            [103, "state_l9", "onOff"],
            [104, "state_l10", "onOff"],
            [105, "state_l11", "onOff"],
            [106, "state_l12", "onOff"],
        ]),
    ],
});
