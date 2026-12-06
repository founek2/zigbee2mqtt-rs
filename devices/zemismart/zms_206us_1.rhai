// Zemismart ZMS-206US-1 — Smart screen switch 1 gang
// Port of the zigbee-herdsman-converters definition (src/devices/zemismart.ts, "ZMS-206US-1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_sa2ueffe" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_zuepxzck" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_lnyz4a6v" },
    ],
    model: "ZMS-206US-1",
    vendor: "Zemismart",
    description: "Smart screen switch 1 gang",

    exposes: [
        e::binary("backlight_mode", access::STATE_SET, "ON", "OFF").with_description("Mode of the backlight").with_category("config"),
        e::switch_(),
        e::numeric("backlight_brightness", access::STATE_SET).with_unit("%").with_description("Brightness of the light").with_value_min(0).with_value_max(100).with_value_step(1),
        e::child_lock(),
        e::enum_("radar_config", access::STATE_SET, ["none", "10s", "20s", "30s", "45s", "60s"]).with_description("Radar Config"),
        e::enum_("switch_color_on", access::STATE_SET, ["red", "blue", "green", "white", "yellow", "magenta", "cyan", "warm_white", "warm_yellow"]).with_description("Switch lightcolor when on"),
        e::enum_("switch_color_off", access::STATE_SET, ["red", "blue", "green", "white", "yellow", "magenta", "cyan", "warm_white", "warm_yellow"]).with_description("Switch lightcolor when off"),
        e::enum_("indicator_status", access::STATE_SET, ["off", "on_off_status", "switch_position"]).with_description("Indicator Light Status"),
        e::enum_("delay_off_schedule", access::STATE_SET, ["red", "blue", "green", "white", "yellow", "magenta", "cyan", "warm_white", "warm_yellow"]).with_description("Switch lightcolor while delayed"),
        e::text("name", access::STATE_SET).with_description("Name for switch"),
        e::enum_("relay_status", access::STATE_SET, ["power_on", "power_off", "restart_memory"]).with_description("Relay status for switch"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Countdown for switch 1").with_value_min(0).with_value_max(43200).with_value_step(1),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [1, "state", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [7, "countdown", "raw"],
            [13, "state", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [14, "relay_status", "raw"],
            [15, "indicator_status", #{ lookup: #{ "off": tuya::enum_(0), "on_off_status": tuya::enum_(1), "switch_position": tuya::enum_(2) } }],
            [16, "backlight_mode", "onOff"],
            [19, "delay_off_schedule", #{ lookup: #{ "red": tuya::enum_(0), "blue": tuya::enum_(1), "green": tuya::enum_(2), "white": tuya::enum_(3), "yellow": tuya::enum_(4), "magenta": tuya::enum_(5), "cyan": tuya::enum_(6), "warmwhite": tuya::enum_(7), "warmyellow": tuya::enum_(8) } }],
            [24, "test_bit", "raw"],
            [29, "relay_status", #{ lookup: #{ "power_off": tuya::enum_(0), "power_on": tuya::enum_(1), "restart_memory": tuya::enum_(2) } }],
            [101, "child_lock", "lockUnlock"],
            [102, "backlight_brightness", "raw"],
            [103, "switch_color_on", #{ lookup: #{ "red": tuya::enum_(0), "blue": tuya::enum_(1), "green": tuya::enum_(2), "white": tuya::enum_(3), "yellow": tuya::enum_(4), "magenta": tuya::enum_(5), "cyan": tuya::enum_(6), "warmwhite": tuya::enum_(7), "warmyellow": tuya::enum_(8) } }],
            [104, "switch_color_off", #{ lookup: #{ "red": tuya::enum_(0), "blue": tuya::enum_(1), "green": tuya::enum_(2), "white": tuya::enum_(3), "yellow": tuya::enum_(4), "magenta": tuya::enum_(5), "cyan": tuya::enum_(6), "warmwhite": tuya::enum_(7), "warmyellow": tuya::enum_(8) } }],
            [105, "name", #{ utf8_bytes: 12 }],
            [111, "radar_config", #{ lookup: #{ "none": tuya::enum_(0), "10s": tuya::enum_(1), "20s": tuya::enum_(2), "30s": tuya::enum_(3), "45s": tuya::enum_(4), "60s": tuya::enum_(5) } }],
            [209, "cycle_schedule", #{ char_codes: 12 }],
        ]),
    ],
});
