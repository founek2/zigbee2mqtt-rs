// Hejhome GKZ-LB431RGBCW-E26 — Z26 RGB+CCT light bulb
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "GKZ-LB431RGBCW-E26").

device(#{
    fingerprint: [
        #{ model_id: "TS0505B", manufacturer_name: "_TZ3210_cnicaghm" },
    ],
    model: "GKZ-LB431RGBCW-E26",
    vendor: "Hejhome",
    description: "Z26 RGB+CCT light bulb",

    extend: [
        tuya::light(#{ color_temp: #{ range: [153, 500] }, color: #{ apply_red_fix: true } }),
    ],
    poll: [#{ interval: 120, actions: [zcl::read("genBasic", ["appVersion"], #{ endpoint: 1 })] }],

    configure: [
        zcl::save_attributes("lightingColorCtrl", #{ colorCapabilities: 29 }, #{ endpoint: 1 }),
    ],
});
