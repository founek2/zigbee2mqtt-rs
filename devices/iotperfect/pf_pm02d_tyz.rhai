// IOTPerfect PF-PM02D-TYZ — Smart water/gas valve
// Port of the zigbee-herdsman-converters definition (src/devices/iotperfect.ts, "PF-PM02D-TYZ").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_vrjkcam9" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_v5xjyphj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_d0ypnbvn" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_v5xjyphj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_d0ypnbvn" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_v5xjyphj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_d0ypnbvn" },
    ],
    model: "PF-PM02D-TYZ",
    vendor: "IOTPerfect",
    description: "Smart water/gas valve",

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::binary("fault", access::STATE, true, false).with_description("Indicates whether a fault was detected").with_category("diagnostic"),
    ],

    extend: [
        tuya::base(#{ query_on_configure: true }),
        tuya::datapoints([
            [1, "state", "onOff"],
            [26, "fault", "fault"],
        ]),
    ],
});
