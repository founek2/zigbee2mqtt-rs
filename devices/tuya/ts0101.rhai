// Tuya TS0101 — Zigbee Socket
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0101").

device(#{
    fingerprint: [
        #{ model_id: "TS0101", manufacturer_name: "_TYZB01_ijihzffk" },
        #{ model_id: "TS0101", manufacturer_name: "_TZ3210_tfxwxklq" },
        #{ model_id: "TS0101", manufacturer_name: "_TZ3210_2dfy6tol" },
    ],
    model: "TS0101",
    vendor: "Tuya",
    description: "Zigbee Socket",
    white_label: [
        #{ vendor: "Larkkey", model: "PS080" },
        #{ vendor: "Mercator Ikuü", model: "SPBS01G" },
        #{ vendor: "Mercator Ikuü", model: "SISW01", description: "Inline Switch", fingerprint: [#{ manufacturer_name: "_TZ3210_2dfy6tol" }] },
    ],

    extend: [
        tuya::base(),
        tuya::on_off(#{}),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
