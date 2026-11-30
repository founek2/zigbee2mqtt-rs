// Tuya TS0301_dual_rail — Top-down bottom-up dual motor shade
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0301_dual_rail").

device(#{
    fingerprint: [
        #{ model_id: "TS0301", manufacturer_name: "_TZE210_inpjmc0h" },
        #{ model_id: "TS0301", manufacturer_name: "_TZE210_yqwse3h5" },
    ],
    model: "TS0301_dual_rail",
    vendor: "Tuya",
    description: "Top-down bottom-up dual motor shade",

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET).with_description("Bottom rail").with_endpoint("bottom"),
        e::cover().with_position().set_access("position", access::STATE_SET).with_description("Top rail").with_endpoint("top"),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [109, "state_bottom", #{ lookup: #{ "OPEN": tuya::enum_(0), "CLOSE": tuya::enum_(1), "STOP": tuya::enum_(2) } }],
            [101, "position_bottom", "coverPositionInverted"],
            [102, "position_bottom", "coverPositionInverted"],
            [1, "state_top", #{ lookup: #{ "OPEN": tuya::enum_(1), "CLOSE": tuya::enum_(0), "STOP": tuya::enum_(2) } }],
            [2, "position_top", "coverPosition"],
            [3, "position_top", "coverPosition"],
            [13, "battery", "raw"],
        ]),
        device_endpoints(#{ endpoints: [["bottom", 1], ["top", 1]] }),
    ],
});
