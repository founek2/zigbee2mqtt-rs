// Orztech _TZE200_7a5ob7xq — 4 gang touch wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/orztech.ts, "_TZE200_7a5ob7xq").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_7a5ob7xq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_7a5ob7xq" },
    ],
    model: "_TZE200_7a5ob7xq",
    vendor: "Orztech",
    description: "4 gang touch wall switch",
    endpoints: #{ t1: 1, t2: 1, b1: 1, b2: 1, c1: 1, c2: 1, c3: 1, c4: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_description("Top left").with_endpoint("t1"),
        e::switch_().with_description("Top right").with_endpoint("t2"),
        e::switch_().with_description("Bottom left").with_endpoint("b1"),
        e::switch_().with_description("Bottom right").with_endpoint("b2"),
        e::switch_().with_description("Switch all").with_endpoint("c1"),
        e::switch_().with_description("Backlight").with_endpoint("c2"),
        e::switch_().with_description("Child lock").with_endpoint("c3"),
        e::switch_().with_description("TT switch").with_endpoint("c4"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_t1", "onOff"],
            [2, "state_t2", "onOff"],
            [3, "state_b1", "onOff"],
            [4, "state_b2", "onOff"],
            [13, "state_c1", "onOff"],
            [16, "state_c2", "onOff"],
            [101, "state_c3", "onOff"],
            [102, "state_c4", "onOff"],
        ]),
    ],
});
