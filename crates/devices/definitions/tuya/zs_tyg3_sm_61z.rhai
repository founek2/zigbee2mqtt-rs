// Tuya ZS-TYG3-SM-61Z — Smart switch (4 gang + 2 scene) with backlight and neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZS-TYG3-SM-61Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_0j5jma9b" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_h2rctifa" },
    ],
    model: "ZS-TYG3-SM-61Z",
    vendor: "Tuya",
    description: "Smart switch (4 gang + 2 scene) with backlight and neutral wire",
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1, l5: 1, l6: 1, state: 1, backlight: 1 },
    multi_endpoint: true,

    exposes: [
        tuya::exposes::switch_().with_description("All Switches"),
        tuya::exposes::switch_().with_endpoint("l1"),
        tuya::exposes::switch_().with_endpoint("l2"),
        tuya::exposes::switch_().with_endpoint("l3"),
        tuya::exposes::switch_().with_endpoint("l4"),
        tuya::exposes::switch_().with_endpoint("l5"),
        tuya::exposes::switch_().with_endpoint("l6"),
        tuya::exposes::backlight_mode_off_on().with_access(access::STATE_SET),
        tuya::exposes::countdown().with_endpoint("l1"),
        tuya::exposes::countdown().with_endpoint("l2"),
        tuya::exposes::countdown().with_endpoint("l3"),
        tuya::exposes::countdown().with_endpoint("l4"),
        tuya::exposes::countdown().with_endpoint("l5"),
        tuya::exposes::countdown().with_endpoint("l6"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
            [3, "state_l3", "onOff"],
            [4, "state_l4", "onOff"],
            [5, "state_l5", "onOff"],
            [6, "state_l6", "onOff"],
            [7, "countdown_l1", "countdown"],
            [8, "countdown_l2", "countdown"],
            [9, "countdown_l3", "countdown"],
            [10, "countdown_l4", "countdown"],
            [11, "countdown_l5", "countdown"],
            [12, "countdown_l6", "countdown"],
            [13, "state", "onOff"],
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
            [16, "backlight_mode", "onOff"],
        ]),
    ],
});
