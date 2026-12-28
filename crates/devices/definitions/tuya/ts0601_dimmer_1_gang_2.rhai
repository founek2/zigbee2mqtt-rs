// Tuya TS0601_dimmer_1_gang_2 — 1 gang smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_dimmer_1_gang_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_whpb9yts" },
    ],
    model: "TS0601_dimmer_1_gang_2",
    vendor: "Tuya",
    description: "1 gang smart dimmer",

    exposes: [
        tuya::exposes::light_brightness(),
        tuya::exposes::countdown(),
        tuya::exposes::light_type(),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        tuya::exposes::backlight_mode_off_normal_inverted().with_access(access::STATE_SET),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [3, "brightness", "scale0_254to0_1000"],
            [4, "light_type", "lightType"],
            [5, "max_brightness", "scale0_254to0_1000"],
            [6, "countdown", "countdown"],
            [14, "power_on_behavior", "powerOnBehavior"],
            [21, "backlight_mode", "backlightModeOffNormalInverted"],
        ]),
    ],
});
