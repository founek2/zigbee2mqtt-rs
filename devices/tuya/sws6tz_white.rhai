// Tuya SWS6TZ-WHITE — 6 gang wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SWS6TZ-WHITE").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_8eazvzo6" },
    ],
    model: "SWS6TZ-WHITE",
    vendor: "Tuya",
    description: "6 gang wall switch",
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1, l5: 1, l6: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::switch_().with_endpoint("l3"),
        e::switch_().with_endpoint("l4"),
        e::switch_().with_endpoint("l5"),
        e::switch_().with_endpoint("l6"),
        e::current(),
        e::power(),
        e::voltage(),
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
            [21, "current", "divideBy1000"],
            [22, "power", "divideBy10"],
            [23, "voltage", "divideBy10"],
        ]),
    ],
});
