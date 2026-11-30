// Lincukoo SZLMR10 — Human Motion & Presence Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "SZLMR10").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_sndkanfr" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_bjf8qum1" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_sndkanfr" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_bjf8qum1" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_sndkanfr" },
    ],
    model: "SZLMR10",
    vendor: "Lincukoo",
    description: "Human Motion & Presence Sensor",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::illuminance(),
        e::numeric("detection_distance", access::STATE_SET).with_unit("m").with_description("Maximum range").with_value_min(3).with_value_max(6).with_value_step(1.5),
        e::numeric("radar_sensitivity", access::STATE_SET).with_description("Sensitivity of the radar").with_value_min(0).with_value_max(9).with_value_step(1),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Fading time").with_value_min(30).with_value_max(300).with_value_step(1),
        e::binary("radar_switch", access::STATE_SET, "ON", "OFF").with_description("Radar switch"),
        e::binary("indicator", access::STATE_SET, "ON", "OFF").with_description("LED indicator"),
        e::enum_("work_mode", access::STATE_SET, ["pir_mode", "radar_mode", "combine_mode"]).with_description("work mode of device"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse0"],
            [20, "illuminance", "raw"],
            [13, "detection_distance", "divideBy100"],
            [16, "radar_sensitivity", "raw"],
            [103, "fading_time", "raw"],
            [101, "indicator", "onOff"],
            [102, "radar_switch", "onOff"],
            [104, "work_mode", #{ lookup: #{ "pir_mode": tuya::enum_(0), "radar_mode": tuya::enum_(1), "combine_mode": tuya::enum_(2) } }],
        ]),
    ],
});
