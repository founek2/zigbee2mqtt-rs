// Tuya MG-ZG02W — 2 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "MG-ZG02W").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_nh9m9emk" },
    ],
    model: "MG-ZG02W",
    vendor: "Tuya",
    description: "2 gang switch",
    endpoints: #{ l1: 1, l2: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
        ]),
    ],
});
