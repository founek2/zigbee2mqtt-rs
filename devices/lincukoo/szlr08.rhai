// Lincukoo SZLR08 — 24GHz millimeter wave radar
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "SZLR08").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_lw5ny7tp" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_lw5ny7tp" },
    ],
    model: "SZLR08",
    vendor: "Lincukoo",
    description: "24GHz millimeter wave radar",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::numeric("detection_distance", access::STATE).with_unit("cm").with_description("Distance of detected person").with_value_min(0).with_value_max(1000).with_value_step(1),
        e::illuminance(),
        e::numeric("installation_height", access::STATE_SET).with_unit("m").with_description("Maximum range").with_value_min(1.5).with_value_max(6).with_value_step(0.75),
        e::numeric("radar_sensitivity", access::STATE_SET).with_description("Sensitivity of the radar").with_value_min(68).with_value_max(90).with_value_step(1),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Fading time").with_value_min(3).with_value_max(1799).with_value_step(1),
        e::binary("relay_switch", access::STATE_SET, "ON", "OFF").with_description("Relay switch"),
        e::binary("radar_switch", access::STATE_SET, "ON", "OFF").with_description("Radar switch"),
        e::binary("indicator", access::STATE_SET, "ON", "OFF").with_description("LED indicator"),
        e::enum_("relay_mode", access::STATE_SET, ["auto", "manual"]).with_description("control mode of the relay"),
        e::enum_("radar_mode", access::STATE_SET, ["people_on", "people_off"]).with_description("radar mode for the relay controlling"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [20, "illuminance", "raw"],
            [13, "installation_height", "divideBy100"],
            [16, "radar_sensitivity", "raw"],
            [19, "detection_distance", "raw"],
            [103, "fading_time", "raw"],
            [101, "indicator", "onOff"],
            [104, "relay_switch", "onOff"],
            [102, "radar_switch", "onOff"],
            [106, "relay_mode", #{ lookup: #{ "auto": tuya::enum_(0), "manual": tuya::enum_(1) } }],
            [107, "radar_mode", #{ lookup: #{ "people_on": tuya::enum_(0), "people_off": tuya::enum_(1) } }],
        ]),
    ],
});
