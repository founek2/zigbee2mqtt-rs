// Lincukoo SZLR08T — 24GHz millimeter wave radar
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "SZLR08T").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_b8vxct9l" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_b8vxct9l" },
    ],
    model: "SZLR08T",
    vendor: "Lincukoo",
    description: "24GHz millimeter wave radar",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::illuminance(),
        e::numeric("installation_height", access::STATE_SET).with_unit("m").with_description("Maximum range").with_value_min(3).with_value_max(5).with_value_step(1),
        e::numeric("radar_sensitivity", access::STATE_SET).with_description("Sensitivity of the radar").with_value_min(0).with_value_max(9).with_value_step(1),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Fading time").with_value_min(5).with_value_max(300).with_value_step(1),
        e::binary("radar_switch", access::STATE_SET, "ON", "OFF").with_description("Radar switch"),
        e::binary("indicator", access::STATE_SET, "ON", "OFF").with_description("LED indicator"),
        e::binary("relay_switch", access::STATE_SET, "ON", "OFF").with_description("Relay switch"),
        e::enum_("relay_mode", access::STATE_SET, ["auto", "manual"]).with_description("control mode of the relay"),
        e::enum_("radar_mode", access::STATE_SET, ["people_on", "people_off"]).with_description("radar mode for the relay controlling"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse0"],
            [20, "illuminance", "raw"],
            [13, "installation_height", "divideBy100"],
            [16, "radar_sensitivity", "raw"],
            [103, "fading_time", "raw"],
            [102, "radar_switch", "onOff"],
            [101, "indicator", "onOff"],
            [104, "relay_switch", "onOff"],
            [106, "relay_mode", #{ lookup: #{ "auto": tuya::enum_(0), "manual": tuya::enum_(1) } }],
            [107, "radar_mode", #{ lookup: #{ "people_on": tuya::enum_(0), "people_off": tuya::enum_(1) } }],
        ]),
    ],
});
