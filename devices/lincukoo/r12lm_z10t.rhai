// Lincukoo R12LM-Z10T — Human motion & presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "R12LM-Z10T").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_hqys6frs" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_hqys6frs" },
    ],
    model: "R12LM-Z10T",
    vendor: "Lincukoo",
    description: "Human motion & presence sensor",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::illuminance(),
        e::enum_("work_mode", access::STATE_SET, ["radar_mode", "combine_mode"]).with_description("work mode of device"),
        e::binary("radar_switch", access::STATE_SET, "ON", "OFF").with_description("Radar switch"),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Fading time").with_value_min(5).with_value_max(60).with_value_step(5),
        e::numeric("detection_distance", access::STATE_SET).with_unit("m").with_description("Maximum range").with_value_min(3).with_value_max(9).with_value_step(1.5),
        e::numeric("radar_sensitivity", access::STATE_SET).with_description("Sensitivity of the radar").with_value_min(0).with_value_max(4).with_value_step(1),
        e::enum_("battery_state", access::STATE, ["low", "middle", "high", "usb"]).with_description("battery state of the sensor").with_category("diagnostic"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse0"],
            [101, "illuminance", "raw"],
            [102, "work_mode", #{ lookup: #{ "radar_mode": tuya::enum_(0), "combine_mode": tuya::enum_(1) } }],
            [103, "radar_switch", "onOff"],
            [104, "fading_time", "raw"],
            [106, "detection_distance", "divideBy100"],
            [107, "radar_sensitivity", "raw"],
            [108, "battery_state", #{ lookup: #{ "low": tuya::enum_(0), "middle": tuya::enum_(1), "high": tuya::enum_(2), "usb": tuya::enum_(3) } }],
        ]),
    ],
});
