// Tuya DS-1450WN — Smart Zigbee Switch with power monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "DS-1450WN").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_mvtclclq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_mvtclclq" },
    ],
    model: "DS-1450WN",
    vendor: "Tuya",
    description: "Smart Zigbee Switch with power monitoring",
    endpoints: #{ "default": 1, usb_a: 1, usb_c: 1, plug_1: 1, plug_2: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("usb_a"),
        e::switch_().with_endpoint("usb_c"),
        e::switch_().with_endpoint("plug_1"),
        e::switch_().with_endpoint("plug_2"),
        e::numeric("countdown_usb_a", access::STATE_SET).with_label("USB A Countdown").with_unit("s").with_description("Countdown timer for USB A").with_value_min(0).with_value_max(86400).with_value_step(1),
        e::numeric("countdown_usb_c", access::STATE_SET).with_label("USB C Countdown").with_unit("s").with_description("Countdown timer for USB C").with_value_min(0).with_value_max(86400).with_value_step(1),
        e::numeric("countdown_plug_1", access::STATE_SET).with_label("Plug 1 Countdown").with_unit("s").with_description("Countdown timer for Plug 1").with_value_min(0).with_value_max(86400).with_value_step(1),
        e::numeric("countdown_plug_2", access::STATE_SET).with_label("Plug 2 Countdown").with_unit("s").with_description("Countdown timer for Plug 2").with_value_min(0).with_value_max(86400).with_value_step(1),
        e::enum_("relay_status", access::STATE_SET, ["memory", "on", "off"]).with_label("Relay Status").with_description("Set the Relay Status"),
        e::binary("switch_backlight", access::STATE_SET, "ON", "OFF").with_label("Switch Backlight").with_description("Enables/disables backlight indicator"),
        e::current(),
        e::power(),
        e::voltage(),
        e::produced_energy(),
        e::child_lock(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_usb_a", "onOff"],
            [2, "state_usb_c", "onOff"],
            [3, "state_plug_1", "onOff"],
            [4, "state_plug_2", "onOff"],
            [7, "countdown_usb_a", "countdown"],
            [8, "countdown_usb_c", "countdown"],
            [9, "countdown_plug_1", "countdown"],
            [10, "countdown_plug_2", "countdown"],
            [14, "relay_status", #{ lookup: #{ "memory": tuya::enum_(0), "on": tuya::enum_(1), "off": tuya::enum_(2) } }],
            [16, "switch_backlight", "onOff"],
            [21, "current", "divideBy10"],
            [22, "power", "divideBy10"],
            [23, "voltage", "divideBy10"],
            [105, "produced_energy", "divideBy10"],
            [106, "child_lock", "lockUnlock"],
        ]),
    ],
});
