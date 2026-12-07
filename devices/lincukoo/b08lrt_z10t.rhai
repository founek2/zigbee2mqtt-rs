// Lincukoo B08LRT-Z10T — 5in1 Sensor Button Switch
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "B08LRT-Z10T").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_cipobaav" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_cipobaav" },
    ],
    model: "B08LRT-Z10T",
    vendor: "Lincukoo",
    description: "5in1 Sensor Button Switch",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::illuminance(),
        e::temperature(),
        e::humidity(),
        e::enum_("action", access::STATE, ["single_click", "double_click", "long_press"]).with_description("Scene switch action").with_category("diagnostic"),
        e::enum_("scene_switch", access::STATE_SET, ["single_click", "double_click", "long_press"]).with_description("Scene switch click"),
        e::binary("radar_switch", access::STATE_SET, "ON", "OFF").with_description("Radar switch"),
        e::enum_("scan_environment", access::STATE_SET, ["start"]).with_description("Set no one environment"),
        e::enum_("scan_result", access::STATE, ["normal", "scanning", "scan_success", "scan_failure", "scan_start"]).with_description("Environment scan result"),
        e::numeric("set_detection_distance", access::STATE_SET).with_unit("m").with_description("Detection distance").with_value_min(3).with_value_max(6).with_value_step(1.5),
        e::numeric("hold_time", access::STATE_SET).with_unit("s").with_description("Hold time").with_value_min(10).with_value_max(60).with_value_step(5),
        e::enum_("temp_unit", access::STATE_SET, ["c", "f"]).with_description("Temperature unit"),
        e::enum_("battery_state", access::STATE, ["low", "middle", "high"]).with_description("Battery state"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse0"],
            [101, "illuminance", "raw"],
            [22, "temperature", "divideBy10"],
            [23, "humidity", "raw"],
            [104, (), #{ from: |v, meta| {
                let action = switch v { 0 => "single_click", 1 => "double_click", 2 => "long_press" };
                if action == () { () } else { #{ action: action, scene_switch: action } }
            } }],
            [104, "scene_switch", #{ lookup: #{ "single_click": tuya::enum_(0), "double_click": tuya::enum_(1), "long_press": tuya::enum_(2) } }],
            [103, "radar_switch", "onOff"],
            [105, "scan_environment", #{ lookup: #{ "start": tuya::enum_(0) } }],
            [8, "scan_result", #{ lookup: #{ "normal": 0, "scanning": 1, "scan_success": 2, "scan_failure": 3, "scan_start": 4 } }],
            [106, "set_detection_distance", "divideBy100"],
            [33, "hold_time", "raw"],
            [26, "temp_unit", #{ lookup: #{ "c": tuya::enum_(0), "f": tuya::enum_(1) } }],
            [108, "battery_state", #{ lookup: #{ "low": tuya::enum_(0), "middle": tuya::enum_(1), "high": tuya::enum_(2) } }],
        ]),
    ],
});
