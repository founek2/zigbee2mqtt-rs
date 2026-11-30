// Tuya MG-ZG01W — 1 gang switch with power meter
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "MG-ZG01W").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_gbagoilo" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_xnwxmj8z" },
    ],
    model: "MG-ZG01W",
    vendor: "Tuya",
    description: "1 gang switch with power meter",

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::voltage(),
        e::current(),
        e::power(),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::binary("backlight_mode", access::STATE_SET, "ON", "OFF").with_description("Mode of the backlight").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [7, "countdown", "countdown"],
            [14, "power_on_behavior", "powerOnBehavior"],
            [16, "backlight_mode", "onOff"],
            [21, "current", "divideBy1000"],
            [22, "power", "divideBy10"],
            [23, "voltage", "divideBy10"],
        ]),
    ],
});
