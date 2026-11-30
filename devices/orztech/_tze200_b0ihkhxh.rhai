// Orztech _TZE200_b0ihkhxh — 1 gang touch wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/orztech.ts, "_TZE200_b0ihkhxh").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_b0ihkhxh" },
    ],
    model: "_TZE200_b0ihkhxh",
    vendor: "Orztech",
    description: "1 gang touch wall switch",
    endpoints: #{ t1: 1, c1: 1, c2: 1, c3: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_description("Switch").with_endpoint("t1"),
        e::switch_().with_description("Switch all").with_endpoint("c1"),
        e::switch_().with_description("Backlight").with_endpoint("c2"),
        e::switch_().with_description("Child lock").with_endpoint("c3"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_t1", "onOff"],
            [13, "state_c1", "onOff"],
            [16, "state_c2", "onOff"],
            [101, "state_c3", "onOff"],
        ]),
    ],
});
