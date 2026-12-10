// Tuya TS0004 — Smart light switch - 4 gang with neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0004").

device(#{
    zigbee_model: ["TS0004"],
    model: "TS0004",
    vendor: "Tuya",
    description: "Smart light switch - 4 gang with neutral wire",
    white_label: [
        #{ vendor: "Tuya", model: "DS-111", description: "Smart light switch - 4 gang with neutral wire", fingerprint: [#{ manufacturer_name: "_TZ3000_mdj7kra9" }] },
        #{ vendor: "MHCOZY", model: "TYWB 4ch-RF", description: "4 channel relay", fingerprint: [#{ manufacturer_name: "_TZ3000_u3oupgdy" }, #{ manufacturer_name: "_TZ3000_imaccztn" }, #{ manufacturer_name: "_TZ3210_imaccztn" }] },
        #{ vendor: "AVATTO", model: "TS0004_1", description: "Smart light switch - 4 gang with neutral wire", fingerprint: [#{ manufacturer_name: "_TZ3000_nivavasg" }, #{ manufacturer_name: "_TZ3000_gexniqbq" }] },
        #{ vendor: "Nova Digital", model: "SA-4", description: "Safira smart light switch - 4 gang", fingerprint: [#{ manufacturer_name: "_TZ3000_iymfxdis" }] },
        #{ vendor: "AVATTO", model: "ZBTS60-04", description: "4 gang switch module with backlight", fingerprint: [#{ manufacturer_name: "_TZ3000_r9e2w7dn" }] },
    ],

    extend: [
        tuya::base(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4]] }),
        tuya::on_off(#{ power_on_behavior2: true, backlight_mode_off_on: true, endpoints: ["l1", "l2", "l3", "l4"], switch_type: #{ if_manufacturer: ["_TZ3000_r9e2w7dn", "_TZ3000_excgg5kb"] } }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
    ],
});
