// Tuya _TZE200_rgeapp2c — Semicom touch panel: 2 switches + 2 shutters
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "_TZE200_rgeapp2c").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_rgeapp2c" },
    ],
    model: "_TZE200_rgeapp2c",
    vendor: "Tuya",
    description: "Semicom touch panel: 2 switches + 2 shutters",
    endpoints: #{ s1: 1, s2: 1, c1: 1, c2: 1 },
    multi_endpoint: true,

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: [
        e::switch_().with_endpoint("s1"),
        e::switch_().with_endpoint("s2"),
        e::cover().with_position().set_access("position", access::STATE_SET).with_endpoint("c1"),
        e::cover().with_position().set_access("position", access::STATE_SET).with_endpoint("c2"),
        e::enum_("state", access::STATE, ["OPEN", "STOP", "CLOSE"]).with_endpoint("c1"),
        e::enum_("state", access::STATE, ["OPEN", "STOP", "CLOSE"]).with_endpoint("c2"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [101, "state_s1", "onOff"],
            [102, "state_s2", "onOff"],
            [1, "state_c1", "coverAction"],
            [2, "position_c1", "coverPosition"],
            [4, "state_c2", "coverAction"],
            [5, "position_c2", "coverPosition"],
        ]),
    ],
});
