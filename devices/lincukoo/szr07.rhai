// Lincukoo SZR07 — 24GHz millimeter wave radar
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "SZR07").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_khoqss0a" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_khoqss0a" },
    ],
    model: "SZR07",
    vendor: "Lincukoo",
    description: "24GHz millimeter wave radar",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::illuminance(),
        e::numeric("detection_distance", access::STATE_SET).with_unit("m").with_description("Maximum range").with_value_min(3).with_value_max(6).with_value_step(1.5),
        e::numeric("radar_sensitivity", access::STATE_SET).with_description("Sensitivity of the radar").with_value_min(0).with_value_max(9).with_value_step(1),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Fading time").with_value_min(5).with_value_max(300).with_value_step(1),
        e::binary("radar_switch", access::STATE_SET, "ON", "OFF").with_description("Radar switch"),
        e::binary("indicator", access::STATE_SET, "ON", "OFF").with_description("LED indicator"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [20, "illuminance", "raw"],
            [13, "detection_distance", "divideBy100"],
            [16, "radar_sensitivity", "raw"],
            [103, "fading_time", "raw"],
            [102, "radar_switch", "onOff"],
            [101, "indicator", "onOff"],
        ]),
    ],
});
