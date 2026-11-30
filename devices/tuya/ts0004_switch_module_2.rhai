// Tuya TS0004_switch_module_2 — 4 gang switch module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0004_switch_module_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0004", manufacturer_name: "_TZ3000_5ajpkyq6" },
        #{ model_id: "TS0004", manufacturer_name: "_TZ3000_knoj8lpk" },
        #{ model_id: "TS0004", manufacturer_name: "_TZ3000_3n2minvf" },
        #{ model_id: "TS0004", manufacturer_name: "_TZ3000_tyg4yiat" },
        #{ model_id: "TS0004", manufacturer_name: "_TZ3210_wts1g2oh" },
    ],
    model: "TS0004_switch_module_2",
    vendor: "Tuya",
    description: "4 gang switch module",
    white_label: [
        #{ vendor: "AVATTO", model: "ZWSM16-4", description: "4 gang switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_5ajpkyq6" }, #{ manufacturer_name: "_TZ3000_3n2minvf" }] },
        #{ vendor: "Moes", model: "ZM4LT4", description: "4-gang switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_tyg4yiat" }] },
        #{ vendor: "iHseno", model: "_TZ3000_knoj8lpk", description: "4 gang switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_knoj8lpk" }] },
    ],
    endpoints: #{ l1: 1, l2: 2, l3: 3, l4: 4 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, on_off_countdown: true, indicator_mode: true, inching_switch: #{ if_manufacturer: ["_TZ3000_tyg4yiat"] }, endpoints: ["l1", "l2", "l3", "l4"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
    ],
});
