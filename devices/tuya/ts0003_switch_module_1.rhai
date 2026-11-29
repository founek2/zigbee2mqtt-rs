// Tuya TS0003_switch_module_1 — 3 gang switch module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0003_switch_module_1").

device(#{
    fingerprint: [
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_vsasbzkf" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_nnwehhst" },
    ],
    model: "TS0003_switch_module_1",
    vendor: "Tuya",
    description: "3 gang switch module",
    white_label: [
        #{ vendor: "OXT", model: "SWTZ23" },
    ],
    endpoints: #{ l1: 1, l2: 2, l3: 3 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, backlight_mode_off_on: true, endpoints: ["l1", "l2", "l3"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
    ],
});
