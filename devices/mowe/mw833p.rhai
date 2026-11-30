// Mowe MW833P — Smart presence sensor (24 GHz mmWave radar)
// Port of the zigbee-herdsman-converters definition (src/devices/mowe.ts, "MW833P").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ops9sidw" },
    ],
    model: "MW833P",
    vendor: "Mowe",
    description: "Smart presence sensor (24 GHz mmWave radar)",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::enum_("human_motion_state", access::STATE, ["none", "peaceful", "motion"]).with_description("Motion state reported by the radar: nobody, present but still, or moving"),
        e::illuminance(),
        e::numeric("body_motion", access::STATE).with_description("Body-motion amplitude, emitted every 5 seconds. 0 means nobody detected").with_value_min(0).with_value_max(100),
        e::enum_("move_direction", access::STATE, ["none", "close_to", "far_away"]).with_description("Direction of the detected movement relative to the sensor"),
        e::numeric("sensitivity", access::STATE_SET).with_description("Radar sensitivity, 1 (least sensitive) to 3 (most sensitive)").with_value_min(1).with_value_max(3).with_value_step(1),
        e::enum_("scene", access::STATE_SET, ["default", "area", "toilet", "bedroom", "parlour", "office", "hotel"]).with_description("Detection profile tuned for the size and use of the room"),
        e::enum_("nobody_time", access::STATE_SET, ["none", "10s", "30s", "1min", "2min", "5min", "10min", "30min", "1hour"]).with_description("How long presence is held after the last detection before clearing"),
        e::binary("radar_self_check", access::STATE_SET, true, false).with_description("Start the radar self-check routine").with_category("config"),
        e::binary("check_end_flag", access::STATE, true, false).with_description("Radar self-check has finished").with_category("diagnostic"),
        e::binary("radar_reset_flag", access::STATE, true, false).with_description("Radar reset marker, pushed by the device").with_category("diagnostic"),
        e::text("radar_detection_data", access::STATE).with_description("Self-check output: '1111' confirms a false presence report, '0000' confirms it was genuine").with_category("diagnostic"),
        e::text("hardware_version", access::STATE).with_description("Radar hardware version").with_category("diagnostic"),
        e::text("soft_version", access::STATE).with_description("Radar firmware version").with_category("diagnostic"),
        e::text("radar_id", access::STATE).with_description("Radar module identifier").with_category("diagnostic"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalseEnum1"],
            [2, "sensitivity", "raw"],
            [101, "radar_reset_flag", "raw"],
            [102, "human_motion_state", #{ lookup: #{ "none": tuya::enum_(0), "peaceful": tuya::enum_(1), "motion": tuya::enum_(2) } }],
            [103, "illuminance", "raw"],
            [104, "radar_detection_data", "raw"],
            [107, "check_end_flag", "raw"],
            [108, "radar_self_check", "raw"],
            [109, "hardware_version", "raw"],
            [110, "soft_version", "raw"],
            [111, "radar_id", "raw"],
            [112, "scene", #{ lookup: #{ "default": tuya::enum_(0), "area": tuya::enum_(1), "toilet": tuya::enum_(2), "bedroom": tuya::enum_(3), "parlour": tuya::enum_(4), "office": tuya::enum_(5), "hotel": tuya::enum_(6) } }],
            [114, "move_direction", #{ lookup: #{ "none": tuya::enum_(0), "close_to": tuya::enum_(1), "far_away": tuya::enum_(2) } }],
            [115, "body_motion", "raw"],
            [131, "nobody_time", #{ lookup: #{ "none": tuya::enum_(0), "10s": tuya::enum_(1), "30s": tuya::enum_(2), "1min": tuya::enum_(3), "2min": tuya::enum_(4), "5min": tuya::enum_(5), "10min": tuya::enum_(6), "30min": tuya::enum_(7), "1hour": tuya::enum_(8) } }],
        ]),
    ],
});
