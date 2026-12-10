// Tuya MG-AU03GPOZLP-XX — Double GPO power point with USB-C and energy monitoring (also sold as Smartlink Automation 'Glass smart double power point with USB-C')
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "MG-AU03GPOZLP-XX").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_lq0ffndf" },
    ],
    model: "MG-AU03GPOZLP-XX",
    vendor: "Tuya",
    description: "Double GPO power point with USB-C and energy monitoring (also sold as Smartlink Automation 'Glass smart double power point with USB-C')",
    white_label: [
        #{ vendor: "EyZEE", model: "0403-MG-GPO04ZSLP", description: "Double GPO socket + USB-C + backlight with energy metering", fingerprint: [#{ manufacturer_name: "_TZE284_lq0ffndf" }] },
    ],

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_description("Left socket").with_endpoint("left"),
        e::switch_().set_access("state", access::STATE_SET).with_description("Right socket").with_endpoint("right"),
        e::voltage(),
        e::current(),
        e::power(),
        e::energy(),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::child_lock(),
        e::binary("backlight_mode", access::STATE_SET, "ON", "OFF").with_description("Touch-panel LED behaviour when the outlet is switched off: ON keeps a dim standby glow, OFF goes fully dark. Has no visible effect while the outlet is switched on.").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_left", "onOff"],
            [2, "state_right", "onOff"],
            [14, "power_on_behavior", "powerOnBehavior"],
            [16, "backlight_mode", "onOff"],
            [20, "energy", "divideBy1000"],
            [21, "current", "divideBy1000"],
            [22, "power", "divideBy10"],
            [23, "voltage", "divideBy10"],
            [101, "child_lock", "lockUnlock"],
        ]),
        device_endpoints(#{ endpoints: [["left", 1], ["right", 1]] }),
    ],
});
