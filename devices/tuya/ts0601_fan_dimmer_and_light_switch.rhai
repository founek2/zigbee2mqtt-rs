// Tuya TS0601_fan_dimmer_and_light_switch — Fan Dimmer and 1 Gang Light Switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_fan_dimmer_and_light_switch").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_bql5khqx" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_2jnoy8dj" },
    ],
    model: "TS0601_fan_dimmer_and_light_switch",
    vendor: "Tuya",
    description: "Fan Dimmer and 1 Gang Light Switch",
    white_label: [
        #{ vendor: "Coswall", model: "X99-G-kbFan-1g-ZG-LN-11" },
        #{ vendor: "Zemismart", model: "ZN2S-RS1E-FL / ZN2S-US1U-FL" },
    ],

    exposes: [
        e::numeric("fan_speed", access::STATE_SET).with_unit("%").with_description("Speed of the fan %").with_value_min(0).with_value_max(100).with_value_step(1),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::binary("light_switch", access::STATE_SET, "ON", "OFF").with_description("Light switch"),
        e::enum_("indicator", access::STATE_SET, ["off", "off/on", "on"]).with_description("LED indicator mode"),
        e::binary("child_lock", access::STATE_SET, "ON", "OFF").with_description("Child Lock"),
        e::numeric("minimum_speed", access::STATE_SET).with_unit("%").with_description("Vitesse minimale du ventilateur").with_value_min(0).with_value_max(100).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [4, "fan_speed", "raw"],
            [5, "light_switch", "onOff"],
            [11, "power_on_behavior", #{ lookup: #{ "off": tuya::enum_(0), "on": tuya::enum_(1), "previous": tuya::enum_(2) } }],
            [12, "indicator", #{ lookup: #{ "off": tuya::enum_(0), "off/on": tuya::enum_(1), "on": tuya::enum_(2) } }],
            [13, "backlight", "onOff"],
            [104, "child_lock", "onOff"],
            [105, "minimum_speed", "raw"],
        ]),
    ],
});
