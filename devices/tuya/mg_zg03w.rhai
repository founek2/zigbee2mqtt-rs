// Tuya MG-ZG03W — 3 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "MG-ZG03W").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_2imwyigp" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_2imwyigp" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_go3tvswy" },
    ],
    model: "MG-ZG03W",
    vendor: "Tuya",
    description: "3 gang switch",
    endpoints: #{ l1: 1, l2: 1, l3: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l3"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
            [3, "state_l3", "onOff"],
        ]),
    ],
});
