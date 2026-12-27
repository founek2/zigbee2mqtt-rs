// Tuya TS0003_switch_3_gang_with_backlight — 3-Gang switch with backlight
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0003_switch_3_gang_with_backlight").

device(#{
    fingerprint: [
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_rhkfbfcv" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_empogkya" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_lubfc1t5" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_lsunm46z" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_v4l4b0lp" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_uilitwsy" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_66fekqhh" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_ok0ggpk7" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3210_ok0ggpk7" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_aknpkt02" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_nwidmc4n" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_pfc7i3kt" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3210_xfbmf71h" },
    ],
    model: "TS0003_switch_3_gang_with_backlight",
    vendor: "Tuya",
    description: "3-Gang switch with backlight",
    white_label: [
        #{ vendor: "Moes", model: "MS-104CZ", description: "3 gang switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_pfc7i3kt" }] },
        #{ vendor: "Lonsonho", model: "X703A", description: "3 Gang switch with backlight", fingerprint: [#{ manufacturer_name: "_TZ3000_rhkfbfcv" }] },
        #{ vendor: "Zemismart", model: "ZM-L03E-Z", description: "3 gang switch with neutral", fingerprint: [#{ manufacturer_name: "_TZ3000_empogkya" }, #{ manufacturer_name: "_TZ3000_lsunm46z" }] },
        #{ vendor: "Zemismart", model: "KES-606US-L3", description: "3 gang switch with neutral", fingerprint: [#{ manufacturer_name: "_TZ3000_uilitwsy" }] },
        #{ vendor: "AVATTO", model: "ZWOT16-W2", description: "2 gang switch and 1 socket", fingerprint: [#{ manufacturer_name: "_TZ3000_66fekqhh" }] },
        #{ vendor: "AVATTO", model: "ZBTS60-03", description: "3 gang switch module with backlight", fingerprint: [#{ manufacturer_name: "_TZ3000_nwidmc4n" }] },
        #{ vendor: "Tuya", model: "M10Z", description: "2 gang switch with 20A power socket", fingerprint: [#{ manufacturer_name: "_TZ3000_lubfc1t5" }] },
        #{ vendor: "Zemismart", model: "ZMO-606-S2", description: "Smart 2 gangs switch with outlet", fingerprint: [#{ manufacturer_name: "_TZ3000_aknpkt02" }] },
        #{ vendor: "Nova Digital", model: "NTZB-02", description: "2 switches and 1 socket with backlight", fingerprint: [#{ manufacturer_name: "_TZ3210_ok0ggpk7" }] },
        #{ vendor: "Nova Digital", model: "SA-WK-2C", description: "Safira smart light switch - 2 gang + socket", fingerprint: [#{ manufacturer_name: "_TZ3210_xfbmf71h" }] },
    ],

    extend: [
        tuya::base(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3]] }),
        tuya::on_off(#{ on_off_countdown: #{ unless_manufacturer: ["_TZ3000_pfc7i3kt"] }, power_on_behavior2: #{ unless_manufacturer: ["_TZ3000_nwidmc4n", "_TZ3210_ok0ggpk7"] }, indicator_mode: #{ unless_manufacturer: ["_TZ3000_nwidmc4n", "_TZ3000_pfc7i3kt"] }, inching_switch: #{ unless_manufacturer: ["_TZ3000_pfc7i3kt", "_TZ3210_ok0ggpk7"] }, backlight_mode_off_on: #{ unless_manufacturer: ["_TZ3000_pfc7i3kt"] }, endpoints: ["l1", "l2", "l3"], power_outage_memory: #{ if_manufacturer: ["_TZ3000_nwidmc4n", "_TZ3210_ok0ggpk7"] }, switch_type: #{ if_manufacturer: ["_TZ3000_nwidmc4n", "_TZ3000_pfc7i3kt"] } }),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
    ],
});
