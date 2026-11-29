// Tuya TS0505B_3 — Zigbee RGB+CCT light
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0505B_3").

device(#{
    fingerprint: [
        #{ model_id: "TS0505B", manufacturer_name: "_TZB210_3zfp8mki" },
        #{ model_id: "TS0505B", manufacturer_name: "_TZB210_gj0ccsar" },
        #{ model_id: "TS0505B", manufacturer_name: "_TZ3210_jaap6jeb" },
    ],
    model: "TS0505B_3",
    vendor: "Tuya",
    description: "Zigbee RGB+CCT light",
    white_label: [
        #{ vendor: "Skydance", model: "WZ5_dim_2", description: "Zigbee & RF 5 in 1 LED controller (DIM mode)", fingerprint: [#{ manufacturer_name: "_TZB210_3zfp8mki" }] },
        #{ vendor: "QA", model: "QADZC5", description: "5 in 1 LED controller", fingerprint: [#{ manufacturer_name: "_TZB210_gj0ccsar" }] },
        #{ vendor: "LEDEPLY", model: "SG45-E26", description: "Zigbee A15 5W Smart Bulbs", fingerprint: [#{ manufacturer_name: "_TZ3210_jaap6jeb" }] },
    ],

    extend: [
        light(#{ color_temp: #{ range: [153, 500] }, color: #{ modes: ["hs"], apply_red_fix: true, enhanced_hue: false } }),
    ],

    configure: [
        zcl::save_attributes("lightingColorCtrl", #{ colorCapabilities: 29 }, #{ endpoint: 1 }),
    ],
});
