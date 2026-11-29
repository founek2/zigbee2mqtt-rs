// Nova Digital FZB-1 — 1-Gang switch with power-on behavior and indicator mode
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "FZB-1").

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_65ajyxua" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_qq9ahj6z" },
    ],
    model: "FZB-1",
    vendor: "Nova Digital",
    description: "1-Gang switch with power-on behavior and indicator mode",
    white_label: [
        #{ vendor: "iHseno", model: "_TZ3000_qq9ahj6z", description: "1-gang touch switch", fingerprint: [#{ manufacturer_name: "_TZ3000_qq9ahj6z" }] },
    ],

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_on_behavior2: true, backlight_mode_off_on: true, indicator_mode: true, inching_switch: true }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
