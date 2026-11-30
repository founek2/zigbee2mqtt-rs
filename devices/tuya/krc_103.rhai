// Videosec KRC-103 — 6 gang kinetic switch actuator
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "KRC-103").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_raz9qavg" },
    ],
    model: "KRC-103",
    vendor: "Videosec",
    description: "6 gang kinetic switch actuator",

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::switch_().with_endpoint("l3"),
        e::switch_().with_endpoint("l4"),
        e::switch_().with_endpoint("l5"),
        e::switch_().with_endpoint("l6"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [19, "state_l1", "onOff"],
            [20, "state_l2", "onOff"],
            [21, "state_l3", "onOff"],
            [22, "state_l4", "onOff"],
            [23, "state_l5", "onOff"],
            [24, "state_l6", "onOff"],
        ]),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 1], ["l3", 1], ["l4", 1], ["l5", 1], ["l6", 1]] }),
    ],
});
