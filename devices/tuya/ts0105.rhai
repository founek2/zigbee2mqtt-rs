// Tuya TS0105 — 3 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0105").

device(#{
    zigbee_model: ["TS0105"],
    model: "TS0105",
    vendor: "Tuya",
    description: "3 gang switch",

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
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 1], ["l3", 1]] }),
    ],
});
