// Tuya TS0601_1gang_switch — 1 gang touch panel switch with backlight and child lock
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_1gang_switch").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_gm8h14wy" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_yxun3xvr" },
    ],
    model: "TS0601_1gang_switch",
    vendor: "Tuya",
    description: "1 gang touch panel switch with backlight and child lock",

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::binary("backlight_mode", access::STATE_SET, "ON", "OFF").with_description("Backlight"),
        e::binary("child_lock", access::STATE_SET, "ON", "OFF").with_description("Child Lock"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
            [16, "backlight_mode", "onOff"],
            [101, "child_lock", "onOff"],
        ]),
    ],
});
