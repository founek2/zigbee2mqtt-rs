// Mowe MW836P — Smart presence sensor with relay (24 GHz mmWave radar + infrared)
// Port of the zigbee-herdsman-converters definition (src/devices/mowe.ts, "MW836P").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_mexuq6lm" },
    ],
    model: "MW836P",
    vendor: "Mowe",
    description: "Smart presence sensor with relay (24 GHz mmWave radar + infrared)",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::illuminance(),
        e::numeric("motion_sensitivity", access::STATE_SET).with_description("Radar sensitivity to a moving person, 1 (least sensitive) to 3 (most sensitive)").with_value_min(1).with_value_max(3).with_value_step(1),
        e::numeric("static_sensitivity", access::STATE_SET).with_description("Radar sensitivity to a still person, 1 (least sensitive) to 3 (most sensitive)").with_value_min(1).with_value_max(3).with_value_step(1),
        e::enum_("detection_range", access::STATE_SET, ["2m", "3m"]).with_description("Maximum detection distance"),
        e::enum_("nobody_time", access::STATE_SET, ["10s", "20s", "30s", "60s", "180s"]).with_description("How long presence is held after the last detection before clearing"),
        e::binary("micro_motion_detection", access::STATE_SET, "ON", "OFF").with_description("Detect very small movements so a still person keeps presence held").with_category("config"),
        e::binary("infrared", access::STATE_SET, "ON", "OFF").with_description("Infrared (PIR) trigger element").with_category("config"),
        e::binary("induction_switch", access::STATE_SET, "ON", "OFF").with_description("Switch presence triggering between the infrared (PIR) element and the radar").with_category("config"),
        e::binary("auto_monitoring", access::STATE_SET, "ON", "OFF").with_description("Let the radar re-baseline its environment automatically while the room is empty").with_category("config"),
        e::binary("relay", access::STATE_SET, "ON", "OFF").with_description("Enable the built-in relay output. Off stops the relay operating (no click); presence reporting is unaffected").with_category("config"),
        e::enum_("relay_delay", access::STATE_SET, ["0", "1", "5", "10", "20", "30"]).with_description("Relay switch-off delay once the room reads vacant, as shown in the Tuya app. 0 = off together with presence").with_category("config"),
        e::binary("relay_off_trigger", access::STATE, true, false).with_description("Pushed by the device when the relay has switched off after its delay, meant for automations").with_category("diagnostic"),
        e::binary("self_test", access::STATE, true, false).with_description("Radar power-on self-test in progress (about 10 s after power-up)").with_category("diagnostic"),
        e::text("hardware_version", access::STATE).with_description("Radar hardware version").with_category("diagnostic"),
        e::text("soft_version", access::STATE).with_description("Radar firmware version").with_category("diagnostic"),
        e::text("radar_id", access::STATE).with_description("Radar module identifier").with_category("diagnostic"),
    ],

    extend: [
        tuya::base(#{ query_on_device_announce: true, query_on_configure: true }),
        tuya::datapoints([
            [1, "presence", "trueFalseEnum1"],
            [101, "auto_monitoring", "onOff"],
            [103, "illuminance", "raw"],
            [104, "infrared", "onOff"],
            [105, "induction_switch", "onOff"],
            [107, "hardware_version", "raw"],
            [108, "soft_version", "raw"],
            [109, "radar_id", "raw"],
            [111, "relay", "onOff"],
            [112, "relay_delay", #{ lookup: #{ "0": tuya::enum_(0), "1": tuya::enum_(1), "5": tuya::enum_(2), "10": tuya::enum_(3), "20": tuya::enum_(4), "30": tuya::enum_(5) } }],
            [113, "relay_off_trigger", "raw"],
            [114, "micro_motion_detection", "onOff"],
            [115, "self_test", "raw"],
            [120, "detection_range", #{ lookup: #{ "2m": tuya::enum_(0), "3m": tuya::enum_(1) } }],
            [122, "motion_sensitivity", "raw"],
            [123, "static_sensitivity", "raw"],
            [133, "nobody_time", #{ lookup: #{ "10s": tuya::enum_(0), "20s": tuya::enum_(1), "30s": tuya::enum_(2), "60s": tuya::enum_(3), "180s": tuya::enum_(4) } }],
        ]),
    ],
});
