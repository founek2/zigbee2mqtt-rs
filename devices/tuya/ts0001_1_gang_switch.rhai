// Tuya TS0001_1_gang_switch — 1 gang switch with backlight
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0001_1_gang_switch").

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_qvmiyxuk" },
    ],
    model: "TS0001_1_gang_switch",
    vendor: "Tuya",
    description: "1 gang switch with backlight",

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_on_behavior2: true, backlight_mode_off_on: true, on_off_countdown: true }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
