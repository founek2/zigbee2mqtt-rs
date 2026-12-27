// Nova Digital NFZB-03 — 3 gang switch with power-on behavior and indicator mode
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "NFZB-03").

device(#{
    fingerprint: [
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_fawk5xjv" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_bvij6kod" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_aracgljk" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3210_fawk5xjv" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3210_aracgljk" },
    ],
    model: "NFZB-03",
    vendor: "Nova Digital",
    description: "3 gang switch with power-on behavior and indicator mode",
    white_label: [
        #{ vendor: "Nova Digital", model: "SA-3", description: "Safira smart light switch - 3 gang", fingerprint: [#{ manufacturer_name: "_TZ3000_aracgljk" }, #{ manufacturer_name: "_TZ3210_aracgljk" }] },
    ],

    extend: [
        tuya::base(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3]] }),
        tuya::on_off(#{ endpoints: ["l1", "l2", "l3"], power_outage_memory: true, switch_type: #{ unless_manufacturer: ["_TZ3210_aracgljk"] }, indicator_mode: true, backlight_mode_off_on: true, inching_switch: true, on_off_countdown: true }),
        tuya::common_private_cluster(),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
    ],
});
