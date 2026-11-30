// Lincukoo R12LM-Z20T — Human Motion & Presence Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "R12LM-Z20T").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_h7oalfxa" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_h7oalfxa" },
    ],
    model: "R12LM-Z20T",
    vendor: "Lincukoo",
    description: "Human Motion & Presence Sensor",

    exposes: [
        e::enum_("scan_environment", access::STATE_SET, ["start"]).with_description("Set no one environment"),
        e::enum_("scan_result", access::STATE, ["normal", "scanning", "scan_success", "scan_failure", "scan_start"]).with_description("Environment scan result"),
        e::enum_("mode", access::STATE_SET, ["radar_mode", "fusion_mode"]).with_description("Device mode"),
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::illuminance(),
        e::binary("radar_switch", access::STATE_SET, "ON", "OFF").with_description("Radar switch"),
        e::numeric("set_detection_distance", access::STATE_SET).with_unit("m").with_description("Detection distance").with_value_min(3).with_value_max(9).with_value_step(1.5),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Fading time").with_value_min(10).with_value_max(60).with_value_step(1),
        e::enum_("battery_state", access::STATE, ["low", "middle", "high", "USB"]).with_description("Battery status"),
        e::binary("switch_night_light", access::STATE_SET, "ON", "OFF").with_description("Night light switch"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse0"],
            [8, "scan_result", #{ lookup: #{ "normal": 0, "scanning": 1, "scan_success": 2, "scan_failure": 3, "scan_start": 4 } }],
            [101, "illuminance", "raw"],
            [102, "mode", #{ lookup: #{ "radar_mode": tuya::enum_(0), "fusion_mode": tuya::enum_(1) } }],
            [103, "radar_switch", "onOff"],
            [105, "scan_environment", #{ lookup: #{ "start": tuya::enum_(0) } }],
            [106, "set_detection_distance", "divideBy100"],
            [33, "fading_time", "raw"],
            [108, "battery_state", #{ lookup: #{ "low": tuya::enum_(0), "middle": tuya::enum_(1), "high": tuya::enum_(2), "USB": tuya::enum_(3) } }],
            [109, "switch_night_light", "onOff"],
        ]),
    ],
});
