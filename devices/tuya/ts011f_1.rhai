// Tuya TS011F_1 — Switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS011F_1").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_8fdayfch" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_1hwjutgo" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_lnggrqqi" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_tvuarksa" },
    ],
    model: "TS011F_1",
    vendor: "Tuya",
    description: "Switch",
    white_label: [
        #{ vendor: "Mumubiz", model: "ZJSB9-80Z" },
        #{ vendor: "KTNNKG", model: "ZB1248-10A", description: "Relay switch", fingerprint: [#{ manufacturer_name: "_TZ3000_8fdayfch" }] },
        #{ vendor: "UseeLink", model: "SM-AZ713", description: "Smart water/gas valve", fingerprint: [#{ manufacturer_name: "_TZ3000_tvuarksa" }] },
    ],

    extend: [
        tuya::base(),
        tuya::on_off(#{}),
    ],
});
