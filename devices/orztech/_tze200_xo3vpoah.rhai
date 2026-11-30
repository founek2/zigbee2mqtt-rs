// Orztech _TZE200_xo3vpoah — 6 gang touch wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/orztech.ts, "_TZE200_xo3vpoah").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_xo3vpoah" },
    ],
    model: "_TZE200_xo3vpoah",
    vendor: "Orztech",
    description: "6 gang touch wall switch",
    endpoints: #{ t1: 1, t2: 1, t3: 1, b1: 1, b2: 1, b3: 1, c1: 1, c2: 1, c3: 1, c4: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_description("Top Left").with_endpoint("t1"),
        e::switch_().with_description("Top Middle").with_endpoint("t2"),
        e::switch_().with_description("Top Right").with_endpoint("t3"),
        e::switch_().with_description("Bottom Left").with_endpoint("b1"),
        e::switch_().with_description("Bottom Middle").with_endpoint("b2"),
        e::switch_().with_description("Bottom Right").with_endpoint("b3"),
        e::switch_().with_description("switch_all").with_endpoint("c1"),
        e::switch_().with_description("backlight").with_endpoint("c2"),
        e::switch_().with_description("child_lock").with_endpoint("c3"),
        e::switch_().with_description("TT_switch").with_endpoint("c4"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_t1", "onOff"],
            [2, "state_t2", "onOff"],
            [3, "state_t3", "onOff"],
            [4, "state_b1", "onOff"],
            [5, "state_b2", "onOff"],
            [6, "state_b3", "onOff"],
            [13, "state_c1", "onOff"],
            [16, "state_c2", "onOff"],
            [101, "state_c3", "onOff"],
            [102, "state_c4", "onOff"],
        ]),
    ],
});
