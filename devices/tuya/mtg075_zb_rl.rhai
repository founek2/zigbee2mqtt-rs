// Tuya MTG075-ZB-RL — 2.4G/5.8G human presence sensor with relay
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "MTG075-ZB-RL").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_sbyx0lm6" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_clrdrnya" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_dtzziy1e" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_iaeejhvf" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_mtoaryre" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_mp902om5" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_pfayrzcw" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_4qznlkbu" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_clrdrnya" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_sbyx0lm6" },
    ],
    model: "MTG075-ZB-RL",
    vendor: "Tuya",
    description: "2.4G/5.8G human presence sensor with relay",
    white_label: [
        #{ vendor: "Tuya", model: "MTG275-ZB-RL", description: "2.4G/5.8G MmWave radar human presence motion sensor", fingerprint: [#{ manufacturer_name: "_TZE204_dtzziy1e" }] },
        #{ vendor: "Tuya", model: "MTG035-ZB-RL", description: "Human presence sensor with relay", fingerprint: [#{ manufacturer_name: "_TZE204_pfayrzcw" }] },
        #{ vendor: "Tuya", model: "MTG235-ZB-RL", description: "24G Human presence sensor with relay", fingerprint: [#{ manufacturer_name: "_TZE204_clrdrnya" }, #{ manufacturer_name: "_TZE200_clrdrnya" }] },
        #{ vendor: "QA", model: "QASZ24R", description: "mmWave 24 Ghz sensor with relay", fingerprint: [#{ manufacturer_name: "_TZE284_4qznlkbu" }, #{ manufacturer_name: "_TZE204_clrdrnya" }] },
    ],

    exposes: |device, options| {
        let exposes = [
            e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
            e::illuminance(),
            e::numeric("target_distance", access::STATE).with_unit("m").with_description("Distance to target"),
            e::numeric("radar_sensitivity", access::STATE_SET).with_description("Detection threshold for the strength of object energy").with_value_min(0).with_value_max(9).with_value_step(1),
            e::numeric("detection_range", access::STATE_SET).with_unit("m").with_description("Maximum distance detected by the sensor").with_value_min(0).with_value_max(8).with_value_step(0.1),
            e::numeric("shield_range", access::STATE_SET).with_unit("m").with_description("Nearest distance detected by the sensor").with_value_min(0).with_value_max(8).with_value_step(0.1),
            e::numeric("entry_sensitivity", access::STATE_SET).with_description("Sensitivity threshold triggered for the first time when the target enters the detection range").with_value_min(0).with_value_max(9).with_value_step(1),
            e::numeric("entry_distance_indentation", access::STATE_SET).with_unit("m").with_description("Indent the distance inward based on the detection distance").with_value_min(0).with_value_max(8).with_value_step(0.1),
            e::numeric("entry_filter_time", access::STATE_SET).with_unit("s").with_description("Sensitivity threshold triggered for the first time when the target enters the detection range ").with_value_min(0).with_value_max(10).with_value_step(0.1),
            e::numeric("departure_delay", access::STATE_SET).with_unit("s").with_description("Confirmation time after the target disappears").with_value_min(0).with_value_max(600).with_value_step(1),
            e::numeric("block_time", access::STATE_SET).with_unit("s").with_description("Time for the target to be detected again after switching from manned(occupy) to unmanned(unoccupy) mode").with_value_min(0).with_value_max(10).with_value_step(0.1),
            e::binary("breaker_status", access::STATE_SET, "ON", "OFF").with_description("Remotely control the breaker in standard mode"),
            e::enum_("breaker_mode", access::STATE_SET, ["standard", "local"]).with_description("Breaker mode: standard is remotely controlled, local is automatic"),
            e::numeric("illuminance_threshold", access::STATE_SET).with_unit("lx").with_description("Illumination threshold for local (automatic) switching mode operation").with_value_min(0).with_value_max(420).with_value_step(0.1),
            e::enum_("status_indication", access::STATE_SET, ["OFF", "ON"]).with_description("Indicator light will flash when human presence is detected"),
            e::enum_("sensor", access::STATE_SET, ["on", "off", "occupied", "unoccupied"]).with_description("The radar sensor can be set in four states: on, off, occupied and unoccupied. For example, if set to occupied, it will continue to maintain presence regardless of whether someone is present or not. If set to unoccupied, the unoccupied state will be maintained permanently."),
        ];
        if device.manufacturer_name in ["_TZE204_clrdrnya", "_TZE204_dtzziy1e"] {
            exposes += [
                e::binary("distance_report", access::STATE_SET, "ON", "OFF").with_description("Report target distance continuously (about once per second), requires MCU firmware 1.0.5 (MTG275-ZB-RL) or 1.0.4 (MTG235-ZB-RL) or newer"),
            ];
        }
        exposes
    },

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [2, "radar_sensitivity", "raw"],
            [3, "shield_range", "divideBy100"],
            [4, "detection_range", "divideBy100"],
            [6, "equipment_status", "raw"],
            [9, "target_distance", "divideBy100"],
            [101, "entry_filter_time", "divideBy10"],
            [102, "departure_delay", "raw"],
            [103, "cline", "raw"],
            [104, "illuminance", "divideBy10"],
            [105, "entry_sensitivity", "raw"],
            [106, "entry_distance_indentation", "divideBy100"],
            [107, "breaker_mode", #{ lookup: #{ "standard": tuya::enum_(0), "local": tuya::enum_(1) } }],
            [108, "breaker_status", #{ lookup: #{ "OFF": tuya::enum_(0), "ON": tuya::enum_(1) } }],
            [109, "status_indication", #{ lookup: #{ "OFF": tuya::enum_(0), "ON": tuya::enum_(1) } }],
            [110, "illuminance_threshold", "divideBy10"],
            [111, "breaker_polarity", #{ lookup: #{ "NC": tuya::enum_(0), "NO": tuya::enum_(1) } }],
            [112, "block_time", "divideBy10"],
            [113, "parameter_setting_result", "raw"],
            [114, "factory_parameters", "raw"],
            [115, "sensor", #{ lookup: #{ "on": tuya::enum_(0), "off": tuya::enum_(1), "occupied": tuya::enum_(2), "unoccupied": tuya::enum_(3) } }],
            [116, "distance_report", #{ lookup: #{ "OFF": tuya::enum_(0), "ON": tuya::enum_(1) } }],
        ]),
    ],
});
