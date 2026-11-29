// Tuya TS0001_switch_module_1 — 1 gang switch module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0001_switch_module_1").

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_myaaknbq" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_cpozgbrx" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_drc9tuqb" },
    ],
    model: "TS0001_switch_module_1",
    vendor: "Tuya",
    description: "1 gang switch module",
    white_label: [
        #{ vendor: "PSMART", model: "T441", description: "1 gang switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_myaaknbq" }] },
        #{ vendor: "PSMART", model: "T461", description: "1 gang switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_cpozgbrx" }] },
        #{ vendor: "Mercator Ikuü", model: "SSWM10-ZB", description: "1 gang switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_drc9tuqb" }] },
    ],

    extend: [
        tuya::base(),
        tuya::on_off(#{ indicator_mode: true, backlight_mode_off_on: true, on_off_countdown: true }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
