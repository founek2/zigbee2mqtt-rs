// Tuya TS0002_basic — 2 gang switch module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0002_basic").
// Its Nous L13Z white label (_TZ3000_ruxexjfz, _TZ3000_hojntt34) is crates/devices/definitions/nous/l13z.rhai.

device(#{
    fingerprint: [
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_01gpyda5" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_bvrlqyj7" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_7ed9cqgi" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_zmy4lslw" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_4xfqlgqo" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_eei0ubpy" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_qaa59zqd" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_lmlsduws" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_fbjdkph9" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_zbfya6h0" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_hznzbl0x" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3210_6smingw0" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3210_jqg2a5yn" },
    ],
    model: "TS0002_basic",
    vendor: "Tuya",
    description: "2 gang switch module",
    white_label: [
        #{ vendor: "OXT", model: "SWTZ22" },
        #{ vendor: "Moes", model: "ZM-104B-M", description: "2 gang switch", fingerprint: [#{ manufacturer_name: "_TZ3000_qaa59zqd" }] },
        #{ vendor: "pcblab.io", model: "RR620ZB", description: "2 gang Zigbee switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_4xfqlgqo" }] },
        #{ vendor: "Mercator Ikuü", model: "SSW02", description: "2 gang switch", fingerprint: [#{ manufacturer_name: "_TZ3000_fbjdkph9" }] },
        #{ vendor: "Aubess", model: "TMZ02", description: "2 gang switch", fingerprint: [#{ manufacturer_name: "_TZ3000_lmlsduws" }] },
        #{ vendor: "RSH", model: "TS0002_basic_2", description: "2 gang switch", fingerprint: [#{ manufacturer_name: "_TZ3000_zbfya6h0" }] },
        #{ vendor: "EKAZA", model: "EKAC-T3092Z", description: "2 gang switch", fingerprint: [#{ manufacturer_name: "_TZ3000_hznzbl0x" }] },
        #{ vendor: "Nova Digital", model: "NTZB-01", description: "1 switch and 1 socket with backlight", fingerprint: [#{ manufacturer_name: "_TZ3210_6smingw0" }] },
        #{ vendor: "Nova Digital", model: "SA-2", description: "Safira smart light switch - 2 gang", fingerprint: [#{ manufacturer_name: "_TZ3210_jqg2a5yn" }] },
    ],
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: #{ unless_manufacturer: ["_TZ3210_jqg2a5yn"] }, endpoints: ["l1", "l2"], power_outage_memory: #{ unless_manufacturer: ["_TZ3210_6smingw0", "_TZ3210_jqg2a5yn"] }, on_off_countdown: #{ if_manufacturer: ["_TZ3000_hznzbl0x", "_TZ3210_6smingw0", "_TZ3210_jqg2a5yn"] }, indicator_mode: #{ if_manufacturer: ["_TZ3210_6smingw0", "_TZ3210_jqg2a5yn"] }, backlight_mode_off_on: #{ if_manufacturer: ["_TZ3210_6smingw0", "_TZ3210_jqg2a5yn"] }, inching_switch: #{ if_manufacturer: ["_TZ3210_jqg2a5yn"] } }),
        tuya::common_private_cluster(),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
    ],
});
