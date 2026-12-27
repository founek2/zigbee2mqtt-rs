// Tuya TS0502B — Light controller
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0502B").

device(#{
    zigbee_model: ["TS0502B"],
    fingerprint: [
        #{ model_id: "TS0503B", manufacturer_name: "_TZB210_lmqquxus" },
    ],
    model: "TS0502B",
    vendor: "Tuya",
    description: "Light controller",
    white_label: [
        #{ vendor: "Mercator Ikuü", model: "SMI7040", description: "Ford Batten Light", fingerprint: [#{ manufacturer_name: "_TZ3000_zw7wr5uo" }] },
        #{ vendor: "Mercator Ikuü", model: "SMD9300", description: "Donovan Panel Light" },
        #{ vendor: "Aldi", model: "F122SB62H22A4.5W", description: "LIGHTWAY smart home LED-lamp - filament", fingerprint: [#{ manufacturer_name: "_TZ3000_g1glzzfk" }] },
        #{ vendor: "Sibling", model: "Light-ZSLL", description: "Linear ceiling LED luminaire", fingerprint: [#{ manufacturer_name: "_TZ3000_bumeauzp" }] },
        #{ vendor: "MiBoxer", model: "FUT035Z+", description: "Dual white LED controller", fingerprint: [#{ manufacturer_name: "_TZ3210_frm6149r" }, #{ manufacturer_name: "_TZ3210_jtifm80b" }, #{ manufacturer_name: "_TZ3210_xwqng7ol" }, #{ manufacturer_name: "_TZB210_lmqquxus" }, #{ manufacturer_name: "_TZB210_ue01a0s2" }] },
        #{ vendor: "MiBoxer", model: "E2-ZR", description: "2 in 1 LED controller", fingerprint: [#{ manufacturer_name: "_TZB210_ayx58ft5" }, #{ manufacturer_name: "_TZB210_eiwanbeb" }] },
        #{ vendor: "MiBoxer", model: "PZ2", description: "2 in 1 LED controller", fingerprint: [#{ manufacturer_name: "_TZB210_0bkzabht" }] },
        #{ vendor: "Lidl", model: "14156408L", description: "Livarno Lux smart LED ceiling light", fingerprint: [#{ manufacturer_name: "_TZ3210_c2iwpxf1" }] },
        #{ vendor: "EcoDim", model: "ED-10032", description: "Zigbee LED filament lamp dimmable E27, bulb A60, Smokey 2000K-4000K", fingerprint: [#{ manufacturer_name: "_TZ3210_09hzmirw" }] },
        #{ vendor: "ECODO", model: "ECD-48V-MGT", description: "Smart Magtrac 12 W magnetic track light, 2700-6500K", fingerprint: [#{ manufacturer_name: "_TZ3210_tlwlmwm6" }] },
        #{ vendor: "Mercator Ikuü", model: "SMCL01-ZB", description: "Ikon ceiling light", fingerprint: [#{ manufacturer_name: "_TZ3000_6dwfra5l" }] },
        #{ vendor: "LUUMR", model: "10024773", description: "Smart LED C35 matt E14 4,2 W", fingerprint: [#{ manufacturer_name: "_TZ3210_claeh5ds" }] },
        #{ vendor: "LUUMR", model: "10010339", description: "Smart LED G9 2,5W CCT Clear", fingerprint: [#{ manufacturer_name: "_TZ3210_tqwyiitv" }] },
        #{ vendor: "ECODO", model: "ECD-SS12", description: "Sunset smart downlight 12 W, 1800-5700K", fingerprint: [#{ manufacturer_name: "_TZ3210_rnj5wxxg" }] },
        #{ vendor: "ECODO", model: "DR-MW-2436", description: "24-36W tunable white smart LED driver", fingerprint: [#{ manufacturer_name: "_TZ3210_3632cjza" }] },
    ],

    from_zigbee: [#{ cluster: "lightingColorCtrl", types: ["raw"], convert: |msg, meta| { if meta.device.manufacturer_name != "_TZB210_ue01a0s2" { return (); } let b = msg.data.raw; if b.len() < 2 { return (); } let raw = b[b.len() - 2] + b[b.len() - 1] * 256; if raw > 1000 { return (); } #{ color_temp: (500.0 - raw * 347.0 / 1000.0).round().to_int() } } }],

    extend: [
        tuya::light(#{ color_temp: #{ range: [153, 500] }, configure_reporting: true }),
    ],

    configure: [
        zcl::save_attributes("lightingColorCtrl", #{ colorCapabilities: 16 }, #{ endpoint: 1 }),
        tuya::configure_magic_packet(),
    ],
});
