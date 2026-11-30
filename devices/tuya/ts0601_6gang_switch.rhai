// Tuya TS0601_6gang_switch — 6 gang touch panel switch with backlight and child lock
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_6gang_switch").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_y8ficeai" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_tokhh9pf" },
    ],
    model: "TS0601_6gang_switch",
    vendor: "Tuya",
    description: "6 gang touch panel switch with backlight and child lock",
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1, l5: 1, l6: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::switch_().with_endpoint("l3"),
        e::switch_().with_endpoint("l4"),
        e::switch_().with_endpoint("l5"),
        e::switch_().with_endpoint("l6"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::binary("backlight_mode", access::STATE_SET, "ON", "OFF").with_description("Backlight"),
        e::binary("child_lock", access::STATE_SET, "ON", "OFF").with_description("Child Lock"),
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
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
            [16, "backlight_mode", "onOff"],
            [101, "child_lock", "onOff"],
        ]),
    ],
});
