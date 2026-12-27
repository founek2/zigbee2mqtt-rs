// Tuya TS0001 — 1 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0001").

device(#{
    zigbee_model: ["TS0001"],
    model: "TS0001",
    vendor: "Tuya",
    description: "1 gang switch",
    white_label: [
        #{ vendor: "CR Smart Home", model: "TS0001", description: "Valve control" },
        #{ vendor: "Lonsonho", model: "X701" },
        #{ vendor: "Bandi", model: "BDS03G1" },
        #{ vendor: "Nous", model: "B1Z", description: "1 gang switch", fingerprint: [#{ manufacturer_name: "_TZ3000_ctftgjwb" }] },
        #{ vendor: "Tuya", model: "XMSJ", description: "Zigbee USB power switch", fingerprint: [#{ manufacturer_name: "_TZ3000_8n7lqbm0" }] },
        #{ vendor: "Tuya", model: "ZG-001", description: "Smart home relay module", fingerprint: [#{ manufacturer_name: "_TZ3000_g8n1n7lg" }] },
        #{ vendor: "Nova Digital", model: "SA-1", description: "Safira smart light switch - 1 gang", fingerprint: [#{ manufacturer_name: "_TZ3000_udl7uyd2" }] },
        #{ vendor: "Moes", model: "ZS-US1-LN", description: "Smart light switch - 1 gang", fingerprint: [#{ manufacturer_name: "_TZ3000_bzzgvet0" }] },
        #{ vendor: "Mowe", model: "MW786Z", description: "Water heater switch", fingerprint: [#{ manufacturer_name: "_TZ3000_cb3aangp" }] },
    ],

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_on_behavior2: #{ if_manufacturer: ["_TZ3000_bzzgvet0", "_TZ3000_p26flek3"] }, switch_type: #{ if_manufacturer: ["_TZ3000_bzzgvet0", "_TZ3000_p26flek3", "_TZ3000_udl7uyd2"] }, backlight_mode_off_on: #{ if_manufacturer: ["_TZ3000_bzzgvet0", "_TZ3000_p26flek3", "_TZ3000_udl7uyd2"] }, indicator_mode: #{ if_manufacturer: ["_TZ3000_p26flek3", "_TZ3000_udl7uyd2"] }, on_off_countdown: #{ if_manufacturer: ["_TZ3000_udl7uyd2"] }, inching_switch: #{ if_manufacturer: ["_TZ3000_udl7uyd2"] } }),
        tuya::common_private_cluster(),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
