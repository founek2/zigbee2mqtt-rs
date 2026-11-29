// Tuya TS011F_2_gang_wall — 2 gang wall outlet
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS011F_2_gang_wall").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_mvn6jl7x" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_raviyuvk" },
        #{ model_id: "TS011F", manufacturer_name: "_TYZB01_hlla45kx" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_92qd4sqa" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_zwaadvus" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_k6fvknrr" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_6s5dc9lx" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_helyqdvs" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_rgpqqmbj" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_8nyaanzb" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_iy2c3n6p" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_46vasa5h" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_qlmnxmac" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_sgb0xhwn" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3210_ph1joc22" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3210_sgb0xhwn" },
    ],
    model: "TS011F_2_gang_wall",
    vendor: "Tuya",
    description: "2 gang wall outlet",
    white_label: [
        #{ vendor: "ClickSmart+", model: "CMA30036", description: "2 gang socket outlet", fingerprint: [#{ manufacturer_name: "_TYZB01_hlla45kx" }] },
        #{ vendor: "Rylike", model: "RY-WS02Z", description: "2 gang socket outlet AU", fingerprint: [#{ manufacturer_name: "_TZ3000_rgpqqmbj" }, #{ manufacturer_name: "_TZ3000_8nyaanzb" }, #{ manufacturer_name: "_TZ3000_iy2c3n6p" }, #{ manufacturer_name: "_TZ3000_46vasa5h" }, #{ manufacturer_name: "_TZ3000_46vasa5h" }] },
        #{ vendor: "Nova Digital", model: "NT-S2", description: "2 gang socket outlet BR", fingerprint: [#{ manufacturer_name: "_TZ3000_sgb0xhwn" }, #{ manufacturer_name: "_TZ3210_sgb0xhwn" }] },
        #{ vendor: "Nova Digital", model: "QZ-S2Q", description: "2 gang socket outlet BR with non-switchable USB", fingerprint: [#{ manufacturer_name: "_TZ3210_ph1joc22" }] },
    ],
    ota: true,
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["power_on_behavior"],

    extend: [
        tuya::base(),
        tuya::on_off(#{ backlight_mode_low_medium_high: true, child_lock: true, endpoints: ["l1", "l2"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
