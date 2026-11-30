// Tuya _TZE204_7lb6j8wg — Semicom touch panel: 3 shutters
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "_TZE204_7lb6j8wg").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_7lb6j8wg" },
    ],
    model: "_TZE204_7lb6j8wg",
    vendor: "Tuya",
    description: "Semicom touch panel: 3 shutters",
    endpoints: #{ c1: 1, c2: 1, c3: 1 },
    multi_endpoint: true,

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET).with_endpoint("c1"),
        e::cover().with_position().set_access("position", access::STATE_SET).with_endpoint("c2"),
        e::cover().with_position().set_access("position", access::STATE_SET).with_endpoint("c3"),
        e::enum_("state", access::STATE, ["OPEN", "STOP", "CLOSE"]).with_endpoint("c1"),
        e::enum_("state", access::STATE, ["OPEN", "STOP", "CLOSE"]).with_endpoint("c2"),
        e::enum_("state", access::STATE, ["OPEN", "STOP", "CLOSE"]).with_endpoint("c3"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_c1", #{ lookup: #{ "OPEN": tuya::enum_(0), "STOP": tuya::enum_(1), "CLOSE": tuya::enum_(2) } }],
            [2, "position_c1", "coverPosition"],
            [4, "state_c2", #{ lookup: #{ "OPEN": tuya::enum_(0), "STOP": tuya::enum_(1), "CLOSE": tuya::enum_(2) } }],
            [5, "position_c2", "coverPosition"],
            [101, "state_c3", #{ lookup: #{ "OPEN": tuya::enum_(0), "STOP": tuya::enum_(1), "CLOSE": tuya::enum_(2) } }],
            [102, "position_c3", "coverPosition"],
        ]),
    ],
});
