// Oz Smart Things DL41-03-10-R-ZB — Oz Smart RGBW Zigbee downlight 10w
// Port of the zigbee-herdsman-converters definition (src/devices/ozsmartthings.ts, "DL41-03-10-R-ZB").

device(#{
    fingerprint: [
        #{ model_id: "TS0505B", manufacturer_name: "_TZ3210_mcm6m1ma" },
        #{ model_id: "TS0505B", manufacturer_name: "_TZ3210_klsm24op" },
        #{ model_id: "TS0505B", manufacturer_name: "_TZ3210_pdqu9pot" },
    ],
    model: "DL41-03-10-R-ZB",
    vendor: "Oz Smart Things",
    description: "Oz Smart RGBW Zigbee downlight 10w",

    extend: [
        tuya::light(#{ color_temp: #{ range: [153, 500] }, color: true }),
    ],
});
