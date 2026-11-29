// Tuya TS011F_wall_outlet — In-wall outlet
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS011F_wall_outlet").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_wxtp7c5y" },
        #{ model_id: "TS011F", manufacturer_name: "_TYZB01_mtunwanm" },
    ],
    model: "TS011F_wall_outlet",
    vendor: "Tuya",
    description: "In-wall outlet",
    white_label: [
        #{ vendor: "Teekar", model: "SWP86-01OG" },
        #{ vendor: "ClickSmart+", model: "CMA30035", description: "1 gang socket outlet", fingerprint: [#{ manufacturer_name: "_TYZB01_mtunwanm" }] },
        #{ vendor: "BSEED", model: "Zigbee Socket" },
    ],

    extend: [
        tuya::base(),
        tuya::on_off(#{ child_lock: true }),
    ],
});
