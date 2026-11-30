// NEO NAS-WV03B2 — Smart sprinkler timer
// Port of the zigbee-herdsman-converters definition (src/devices/neo.ts, "NAS-WV03B2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_a9ojznj8" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_a9ojznj8" },
    ],
    model: "NAS-WV03B2",
    vendor: "NEO",
    description: "Smart sprinkler timer",

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::enum_("status", access::STATE, ["off", "on_auto", "button_locked", "on_manual_app", "on_manual_button"]).with_description("Status"),
        e::enum_("refresh", access::STATE_SET, ["refresh"]).with_description("Refresh the device status").with_category("config"),
        e::numeric("countdown", access::STATE_SET).with_unit("min").with_description("Turn off the sprinkler after set duration (one time action)").with_value_min(1).with_value_max(240).with_value_step(1),
        e::numeric("on_with_countdown", access::STATE_SET).with_unit("min").with_description("Turn on the sprinkler and start countdown").with_value_min(1).with_value_max(240).with_value_step(1),
        e::numeric("countdown_left", access::STATE).with_unit("min").with_description("Time left in the countdown").with_value_min(0).with_value_max(240).with_value_step(1),
        e::numeric("single_watering_duration", access::STATE).with_unit("s").with_description("Duration of last watering"),
        e::binary("fault", access::STATE, true, false).with_description("Indicates whether a fault was detected").with_category("diagnostic"),
        e::child_lock(),
        e::battery(),
    ],

    extend: [
        tuya::base(#{ time_start: "2000" }),
        tuya::datapoints([
            [1, "state", "onOff"],
            [3, "status", #{ lookup: #{ "off": tuya::enum_(0), "on_auto": tuya::enum_(1), "button_locked": tuya::enum_(2), "on_manual_app": tuya::enum_(3), "on_manual_button": tuya::enum_(4) } }],
            [5, "countdown", "raw"],
            [6, "countdown_left", "raw"],
            [11, "battery", "raw"],
            [19, "fault", "fault"],
            [37, "weather_delay", #{ lookup: #{ "24h": tuya::enum_(0), "48h": tuya::enum_(1), "72h": tuya::enum_(2), "cancel": tuya::enum_(3) } }],
            [38, "normal_timer", "raw"],
            [42, "weather_switch", "onOff"],
            [47, "smart_irrigation", "onOff"],
            [101, "on_with_countdown", "raw"],
            [104, "child_lock", "lockUnlock"],
            [106, "single_watering_duration", "raw"],
            [107, "refresh", "refresh"],
        ]),
    ],
});
