// Tuya CTL-R1-TY-Zigbee — 24G radar human presence motion sensor.
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "CTL-R1-TY-Zigbee").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_e9ajs4ft" },
    ],
    model: "CTL-R1-TY-Zigbee",
    vendor: "Tuya",
    description: "24G radar human presence motion sensor.",

    exposes: [
        e::illuminance(),
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::numeric("presence_sensitivity", access::STATE_SET).with_unit("%").with_description("Presence sensitivity").with_value_min(0).with_value_max(100).with_value_step(1),
        e::numeric("detection_range", access::STATE_SET).with_unit("m").with_description("Detection range").with_value_min(1.5).with_value_max(4.5).with_value_step(0.1),
        e::numeric("detection_delay", access::STATE_SET).with_unit("s").with_description("Presence detection delay").with_value_min(1).with_value_max(600).with_value_step(1),
        e::numeric("illuminance_treshold_max", access::STATE_SET).with_unit("lx").with_description("The max illuminance threshold to turn on the light").with_value_min(0).with_value_max(2000).with_value_step(1),
        e::numeric("illuminance_treshold_min", access::STATE_SET).with_unit("lx").with_description("The min illuminance threshold to turn on the light").with_value_min(0).with_value_max(2000).with_value_step(1),
        e::binary("presence_illuminance_switch", access::STATE_SET, true, false).with_description("Whether to enable 'light_switch' illumination is between min/max threshold"),
        e::binary("light_switch", access::STATE, "ON", "OFF").with_description("This state will determine the light on/off based on the lighting threshold and presence sensing"),
        e::binary("light_linkage", access::STATE_SET, true, false).with_description("Light linkage"),
        e::enum_("detection_method", access::STATE_SET, ["only_move", "exist_move"]).with_description("When 'only_move' is used, presence will only be triggered when there is movement"),
        e::enum_("indicator_light", access::STATE_SET, ["presence", "off", "on"]).with_description("Controls when the indicator light is turned on"),
        e::binary("identify", access::STATE_SET, true, false).with_description("After turning on, the indicator light quickly flashes, used to locate devices"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [2, "presence_sensitivity", "raw"],
            [4, "detection_range", "divideBy10"],
            [101, "illuminance", "raw"],
            [102, "illuminance_treshold_max", "raw"],
            [103, "illuminance_treshold_min", "raw"],
            [104, "detection_delay", "raw"],
            [109, "presence_illuminance_switch", "trueFalseEnum1"],
            [105, "light_switch", "onOff"],
            [106, "light_linkage", "trueFalseEnum1"],
            [107, "indicator_light", #{ lookup: #{ "presence": tuya::enum_(0), "off": tuya::enum_(1), "on": tuya::enum_(2) } }],
            [108, "detection_method", #{ lookup: #{ "only_move": tuya::enum_(0), "exist_move": tuya::enum_(1) } }],
            [113, "find_switch", "raw"],
        ]),
    ],
});
