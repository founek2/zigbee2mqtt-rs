// Tuya TS0002 — 2-Gang switch with backlight, countdown and inching
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0002").

device(#{
    zigbee_model: ["TS0002"],
    model: "TS0002",
    vendor: "Tuya",
    description: "2-Gang switch with backlight, countdown and inching",
    white_label: [
        #{ vendor: "Zemismart", model: "TB26-2", description: "2 Gang switch with backlight, countdown, inching", fingerprint: [#{ manufacturer_name: "_TZ3000_ywubfuvt" }] },
        #{ vendor: "Zemismart", model: "ZM-CSW002-D_switch" },
        #{ vendor: "Lonsonho", model: "X702" },
        #{ vendor: "AVATTO", model: "ZTS02" },
        #{ vendor: "PSMART", model: "T462", description: "2 Gang switch with backlight, countdown, inching", fingerprint: [#{ manufacturer_name: "_TZ3000_wnzoyohq" }] },
        #{ vendor: "Nova Digital", model: "FZB-2", description: "2-Gang switch with backlight, countdown and inching", fingerprint: [#{ manufacturer_name: "_TZ3000_5ksufhqi" }] },
        #{ vendor: "iHseno", model: "_TZ3000_zxrfobzw", description: "2-gang touch switch", fingerprint: [#{ manufacturer_name: "_TZ3000_zxrfobzw" }] },
        #{ vendor: "Moes", model: "ZM4LT2", description: "2-gang switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_criiahcg" }] },
        #{ vendor: "Tuya", model: "ZG-2002-RF", description: "Three mode Zigbee Switch", fingerprint: [#{ manufacturer_name: "_TZ3000_lugaswf8" }, #{ manufacturer_name: "_TZ3000_nuenzetq" }, #{ manufacturer_name: "_TZ3000_ruldv5dt" }, #{ manufacturer_name: "_TZ3210_nuenzetq" }] },
    ],
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, power_on_behavior2: true, backlight_mode_off_on: #{ unless_manufacturer: ["_TZ3000_criiahcg"] }, indicator_mode: true, on_off_countdown: true, inching_switch: true, endpoints: ["l1", "l2"] }),
        custom_cluster("manuSpecificTuya4", 57344, #{ "random_timing": #{ id: 53249, type: 66 }, "cycle_timing": #{ id: 53250, type: 66 }, "inching": #{ id: 53251, type: 66 } }, #{ commands: #{ "setRandomTiming": #{ id: 247, parameters: [#{ "name": "payload", "type": 1008 }] }, "setCycleTiming": #{ id: 248, parameters: [#{ "name": "payload", "type": 1008 }] }, "setInchingSwitch": #{ id: 251, parameters: [#{ "name": "payload", "type": 1008 }] } } }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
    ],
});
