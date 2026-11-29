// Tuya WHD02 — Wall switch module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "WHD02").

device(#{
    zigbee_model: ["AY301Z"],
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_hktqahrq" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_q6a3tepg" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_skueekg3" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_npzfdcof" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_5ng23zjs" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_rmjr4ufz" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_v7gnj3ad" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_3a9beq8a" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_ark8nv4y" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_mx3vgyea" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_fdxihpp7" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_qsp2pwtf" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_kycczpw8" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_46t1rvdu" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_bhcpnvud" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_i9oy2rdq" },
        #{ model_id: "TS000F", manufacturer_name: "_TZ3000_hktqahrq" },
        #{ model_id: "TS000F", manufacturer_name: "_TZ3000_m9af2l6g" },
        #{ model_id: "TS000F", manufacturer_name: "_TZ3000_mx3vgyea" },
        #{ model_id: "TS000F", manufacturer_name: "_TZ3000_skueekg3" },
        #{ model_id: "TS000F", manufacturer_name: "_TZ3000_dlhhrhs8" },
        #{ model_id: "TS000F", manufacturer_name: "_TZ3000_fdxihpp7" },
    ],
    model: "WHD02",
    vendor: "Tuya",
    description: "Wall switch module",
    white_label: [
        #{ vendor: "Tuya", model: "iHSW02" },
        #{ vendor: "AOYAN", model: "AY301Z", description: "Wall switch module", fingerprint: [#{ model_id: "AY301Z" }, #{ manufacturer_name: "AOYAN" }] },
        #{ vendor: "Tuya", model: "QS-zigbee-S08-16A-RF", description: "Wall switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_dlhhrhs8" }] },
    ],

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, on_off_countdown: true }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
