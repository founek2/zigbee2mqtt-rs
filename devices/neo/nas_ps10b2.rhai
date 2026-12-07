// NEO NAS-PS10B2 — Human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/neo.ts, "NAS-PS10B2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_1youk3hj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_1youk3hj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_1youk3hj" },
    ],
    model: "NAS-PS10B2",
    vendor: "NEO",
    description: "Human presence sensor",
    white_label: [
        #{ vendor: "RTX", model: "ZPS4", description: "Human presence sensor", fingerprint: [#{ manufacturer_name: "_TZE28C1000000_1youk3hj" }] },
    ],

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::enum_("human_motion_state", access::STATE, ["none", "small", "large"]).with_description("Human Motion State"),
        e::numeric("dis_current", access::STATE).with_label("Current distance").with_unit("cm").with_description("Current distance of detected motion").with_value_min(0).with_value_max(600).with_value_step(1),
        e::numeric("presence_time", access::STATE_SET).with_unit("s").with_description("Presence Time").with_value_min(3).with_value_max(600).with_value_step(1),
        e::numeric("motion_far_detection", access::STATE_SET).with_unit("cm").with_description("Motion Range Detection").with_value_min(150).with_value_max(600).with_value_step(75),
        e::numeric("motion_sensitivity", access::STATE_SET).with_description("Motion Detection Sensitivity").with_value_min(0).with_value_max(7).with_value_step(1),
        e::numeric("motionless_sensitivity", access::STATE_SET).with_description("Motionless Detection Sensitivity").with_value_min(0).with_value_max(7).with_value_step(1),
        e::enum_("work_mode", access::STATE_SET, ["manual", "auto"]).with_description("Work Mode"),
        e::binary("output_switch", access::STATE_SET, "ON", "OFF").with_description("Output Switch"),
        e::numeric("output_time", access::STATE_SET).with_unit("s").with_description("Output Times").with_value_min(10).with_value_max(1800),
        e::binary("led_switch", access::STATE_SET, "ON", "OFF").with_description("Led Switch"),
        e::enum_("lux_value", access::STATE_SET, ["10_lux", "20_lux", "50_lux", "24h"]).with_description("Lux Value"),
    ],

    extend: [
        tuya::base(#{ query_on_device_announce: true }),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [11, "human_motion_state", #{ lookup: #{ "none": 0, "small": 1, "large": 2 } }],
            [19, "dis_current", "raw"],
            [12, "presence_time", #{ from: |v, meta| if v >= 3 && v <= 600 { v } else { () }, to: "raw" }],
            [13, "motion_far_detection", "raw"],
            [15, "motion_sensitivity", "raw"],
            [16, "motionless_sensitivity", "raw"],
            [101, "work_mode", #{ lookup: #{ "manual": tuya::enum_(0), "auto": tuya::enum_(1) } }],
            [104, "output_switch", "onOff"],
            [103, "output_time", "raw"],
            [105, "led_switch", "onOff"],
            [102, "lux_value", #{ lookup: #{ "10_lux": tuya::enum_(0), "20_lux": tuya::enum_(1), "50_lux": tuya::enum_(2), "24h": tuya::enum_(3) } }],
        ]),
    ],
});
