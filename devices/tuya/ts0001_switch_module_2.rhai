// Tuya TS0001_switch_module_2 — 1 gang switch with backlight
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0001_switch_module_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_gbshwgag" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_blhvsaqf" },
    ],
    model: "TS0001_switch_module_2",
    vendor: "Tuya",
    description: "1 gang switch with backlight",

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_on_behavior2: true, backlight_mode_off_on: true, indicator_mode: true }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
