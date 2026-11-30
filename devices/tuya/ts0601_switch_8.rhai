// ZYXH TS0601_switch_8 — 8 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_switch_8").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_vmcgja59" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_dvosyycn" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_dvosyycn" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_wktrysab" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_wktrysab" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_tdhnhhiy" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ad2jkxwh" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_72bewjky" },
    ],
    model: "TS0601_switch_8",
    vendor: "ZYXH",
    description: "8 gang switch",
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1, l5: 1, l6: 1, l7: 1, l8: 1 },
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
        ]),
    ],
});
