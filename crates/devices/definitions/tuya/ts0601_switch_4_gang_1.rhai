// Tuya TS0601_switch_4_gang_1 — 4 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_switch_4_gang_1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_aqnazj70" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_di3tfv5b" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_mexisfik" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_mexisfik" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_6wi2mope" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_6wi2mope" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_iik0pquw" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_aagrxlbd" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_f5efvtbv" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_f5efvtbv" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_lbhh5o6z" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_lbhh5o6z" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_lbhh5o6z" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_58of2pfn" },
    ],
    model: "TS0601_switch_4_gang_1",
    vendor: "Tuya",
    description: "4 gang switch",
    white_label: [
        #{ vendor: "ZYXH", model: "TY-04Z", description: "4 gang switch", fingerprint: [#{ manufacturer_name: "_TZE204_iik0pquw" }] },
        #{ vendor: "Norklmes", model: "MKS-CM-W5" },
        #{ vendor: "Somgoms", model: "ZSQB-SMB-ZB" },
        #{ vendor: "Moes", model: "WS-EUB1-ZG" },
        #{ vendor: "AVATTO", model: "ZGB-WS-EU" },
        #{ vendor: "AVATTO", model: "WSMD-4", description: "4 gang switch", fingerprint: [#{ manufacturer_name: "_TZE204_f5efvtbv" }, #{ manufacturer_name: "_TZE284_f5efvtbv" }] },
        #{ vendor: "AVATTO", model: "ZWSMD-4", description: "4 gang switch", fingerprint: [#{ manufacturer_name: "_TZE204_lbhh5o6z" }, #{ manufacturer_name: "_TZE284_lbhh5o6z" }, #{ manufacturer_name: "_TZE28C1000000_lbhh5o6z" }] },
        #{ vendor: "Tuya", model: "MG-ZG04W", description: "4 gang switch", fingerprint: [#{ manufacturer_name: "_TZE204_mexisfik" }] },
        #{ vendor: "Tuya", model: "DIY-DC-04", description: "4 gang relay board", fingerprint: [#{ manufacturer_name: "_TZE204_58of2pfn" }] },
    ],
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1 },
    multi_endpoint: true,

    exposes: [
        tuya::exposes::switch_().with_endpoint("l1"),
        tuya::exposes::switch_().with_endpoint("l2"),
        tuya::exposes::switch_().with_endpoint("l3"),
        tuya::exposes::switch_().with_endpoint("l4"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
            [3, "state_l3", "onOff"],
            [4, "state_l4", "onOff"],
        ]),
    ],
});
