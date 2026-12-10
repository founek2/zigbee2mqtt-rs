// Moes ZS-D3 — Intelligent dimming switch - 3 gang
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZS-D3").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_vizxbhco" },
    ],
    model: "ZS-D3",
    vendor: "Moes",
    description: "Intelligent dimming switch - 3 gang",
    endpoints: #{ l1: 1, l2: 1, l3: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::switch_().with_endpoint("l3"),
        e::numeric("brightness_1", access::STATE_SET).with_description("Channel 1 brightness").with_value_min(10).with_value_max(1000).with_value_step(1),
        e::numeric("brightness_min_1", access::STATE_SET).with_description("Channel 1 minimum brightness").with_value_min(10).with_value_max(1000).with_value_step(1),
        e::numeric("brightness_max_1", access::STATE_SET).with_description("Channel 1 maximum brightness").with_value_min(10).with_value_max(1000).with_value_step(1),
        e::numeric("countdown_1", access::STATE_SET).with_unit("s").with_description("Channel 1 countdown").with_value_min(0).with_value_max(86400).with_value_step(1),
        e::numeric("brightness_2", access::STATE_SET).with_description("Channel 2 brightness").with_value_min(10).with_value_max(1000).with_value_step(1),
        e::numeric("brightness_min_2", access::STATE_SET).with_description("Channel 2 minimum brightness").with_value_min(10).with_value_max(1000).with_value_step(1),
        e::numeric("brightness_max_2", access::STATE_SET).with_description("Channel 2 maximum brightness").with_value_min(10).with_value_max(1000).with_value_step(1),
        e::numeric("countdown_2", access::STATE_SET).with_unit("s").with_description("Channel 2 countdown").with_value_min(0).with_value_max(86400).with_value_step(1),
        e::enum_("relay_status", access::STATE_SET, ["off", "on", "memory"]).with_description("Relay mode after power restoration"),
        e::numeric("brightness_3", access::STATE_SET).with_description("Channel 3 brightness").with_value_min(10).with_value_max(1000).with_value_step(1),
        e::numeric("brightness_min_3", access::STATE_SET).with_description("Channel 3 minimum brightness").with_value_min(10).with_value_max(1000).with_value_step(1),
        e::numeric("brightness_max_3", access::STATE_SET).with_description("Channel 3 maximum brightness").with_value_min(10).with_value_max(1000).with_value_step(1),
        e::numeric("countdown_3", access::STATE_SET).with_unit("s").with_description("Channel 3 countdown").with_value_min(0).with_value_max(86400).with_value_step(1),
        e::enum_("light_mode", access::STATE_SET, ["none", "relay", "pos"]).with_description("Indicator light mode"),
        e::binary("switch_backlight", access::STATE_SET, "ON", "OFF").with_description("Backlight switch"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "brightness_1", "raw"],
            [3, "brightness_min_1", "raw"],
            [5, "brightness_max_1", "raw"],
            [6, "countdown_1", "raw"],
            [7, "state_l2", "onOff"],
            [8, "brightness_2", "raw"],
            [9, "brightness_min_2", "raw"],
            [11, "brightness_max_2", "raw"],
            [12, "countdown_2", "raw"],
            [14, "relay_status", #{ lookup: #{ "off": tuya::enum_(0), "on": tuya::enum_(1), "memory": tuya::enum_(2) } }],
            [15, "state_l3", "onOff"],
            [16, "brightness_3", "raw"],
            [17, "brightness_min_3", "raw"],
            [19, "brightness_max_3", "raw"],
            [20, "countdown_3", "raw"],
            [21, "light_mode", #{ lookup: #{ "none": tuya::enum_(0), "relay": tuya::enum_(1), "pos": tuya::enum_(2) } }],
            [26, "switch_backlight", "onOff"],
        ]),
    ],
});
