// Tuya TS0003_switch_module_2 — 3 gang switch module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0003_switch_module_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_4o16jdca" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_odzoiovu" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_f6pgzqob" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_hbic3ka3" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_lvhy15ix" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_mhhxxjrs" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_iv4eq7eh" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_mzcp0of6" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3210_aksyshpw" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_bu47m8pv" },
    ],
    model: "TS0003_switch_module_2",
    vendor: "Tuya",
    description: "3 gang switch module",
    white_label: [
        #{ vendor: "AVATTO", model: "ZWSM16-3", description: "3 gang switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_hbic3ka3" }, #{ manufacturer_name: "_TZ3000_iv4eq7eh" }] },
        #{ vendor: "iHseno", model: "_TZ3000_mhhxxjrs", description: "3 gang switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_mhhxxjrs" }] },
        #{ vendor: "Moes", model: "ZM4LT3", description: "3-gang switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_mzcp0of6" }] },
        #{ vendor: "ARTDNA", model: "Z20-IK03F", description: "3 gang F style switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_bu47m8pv" }] },
        #{ vendor: "EKAZA", model: "EKAC-T3093Z", description: "3 gang switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_f6pgzqob" }] },
    ],
    endpoints: #{ l1: 1, l2: 2, l3: 3 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, on_off_countdown: true, indicator_mode: true, inching_switch: #{ if_manufacturer: ["_TZ3000_mzcp0of6"] }, endpoints: ["l1", "l2", "l3"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
    ],
});
