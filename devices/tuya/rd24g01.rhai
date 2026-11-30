// Tuya RD24G01 — 24GHz human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "RD24G01").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_no6qtgtl" },
    ],
    model: "RD24G01",
    vendor: "Tuya",
    description: "24GHz human presence sensor",

    exposes: [
        e::enum_("presence_state", access::STATE, ["none", "motion", "stationary"]).with_description("Presence state: none, motion, or stationary"),
        e::numeric("target_distance_closest", access::STATE).with_unit("m").with_description("Closest target distance"),
        e::numeric("near_detection", access::STATE_SET).with_unit("m").with_description("Minimum detection range").with_value_min(0.1).with_value_max(6),
        e::numeric("far_detection", access::STATE_SET).with_unit("m").with_description("Maximum detection range").with_value_min(0.1).with_value_max(6),
        e::numeric("static_sensitivity", access::STATE_SET).with_description("Static presence sensitivity").with_value_min(0).with_value_max(10),
        e::numeric("motion_sensitivity", access::STATE_SET).with_description("Motion sensitivity").with_value_min(0).with_value_max(10),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence_state", #{ lookup: #{ "none": 0, "motion": 1, "stationary": 2 } }],
            [3, "near_detection", "divideBy100"],
            [4, "far_detection", "divideBy100"],
            [9, "target_distance_closest", "divideBy100"],
            [101, "static_sensitivity", "raw"],
            [102, "motion_sensitivity", "raw"],
        ]),
    ],
});
