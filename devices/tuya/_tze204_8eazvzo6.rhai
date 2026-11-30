// Tuya _TZE204_8eazvzo6 — Semicom touch panel: 6 switches
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "_TZE204_8eazvzo6").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_8eazvzo6" },
    ],
    model: "_TZE204_8eazvzo6",
    vendor: "Tuya",
    description: "Semicom touch panel: 6 switches",
    endpoints: #{ s1: 1, s2: 1, s3: 1, s4: 1, s5: 1, s6: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("s1"),
        e::switch_().with_endpoint("s2"),
        e::switch_().with_endpoint("s3"),
        e::switch_().with_endpoint("s4"),
        e::switch_().with_endpoint("s5"),
        e::switch_().with_endpoint("s6"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_s1", "onOff"],
            [2, "state_s2", "onOff"],
            [3, "state_s3", "onOff"],
            [4, "state_s4", "onOff"],
            [5, "state_s5", "onOff"],
            [6, "state_s6", "onOff"],
        ]),
    ],
});
