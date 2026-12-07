// Zemismart KES-606US-L1 — Smart light switch - 1 gang (US)
// Port of the zigbee-herdsman-converters definition (src/devices/zemismart.ts, "KES-606US-L1").

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_w5s3mbyn" },
    ],
    model: "KES-606US-L1",
    vendor: "Zemismart",
    description: "Smart light switch - 1 gang (US)",

    exposes: [
        e::enum_("indicator_mode", access::ALL, ["off", "off/on", "on/off", "on"]).with_description("LED indicator mode").with_category("config"),
    ],

    from_zigbee: [tuya::fz_power_on_behavior_2(), tuya::fz_indicator_mode()],
    to_zigbee: [tuya::tz_power_on_behavior_2(), #{ key: ["indicator_mode"],
           // tuya.tz.backlight_indicator_mode_1 with only this key
           convert_set: |key, value, meta| tuya::tz_backlight_indicator_mode_1().convert_set(key, value, meta),
           convert_get: |key, meta| tuya::tz_backlight_indicator_mode_1().convert_get(key, meta) }],

    extend: [
        tuya::base(),
        on_off(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
