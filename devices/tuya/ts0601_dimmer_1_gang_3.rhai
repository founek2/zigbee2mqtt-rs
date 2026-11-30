// Tuya TS0601_dimmer_1_gang_3 — 1 gang smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_dimmer_1_gang_3").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_qzaing2g" },
    ],
    model: "TS0601_dimmer_1_gang_3",
    vendor: "Tuya",
    description: "1 gang smart dimmer",

    exposes: [
        e::light().with_brightness().set_access("state", access::STATE_SET).set_access("brightness", access::STATE_SET),
        e::voltage(),
        e::current(),
        e::power(),
        e::child_lock(),
        e::binary("backlight_mode", access::ALL, "ON", "OFF").with_description("Mode of the backlight").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [16, "backlight_mode", "onOff"],
            [21, "current", "divideBy1000"],
            [22, "power", "divideBy10"],
            [23, "voltage", "divideBy10"],
            [101, "child_lock", "lockUnlock"],
            [141, "state", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [142, "brightness", "scale0_254to0_1000"],
        ]),
    ],
});
