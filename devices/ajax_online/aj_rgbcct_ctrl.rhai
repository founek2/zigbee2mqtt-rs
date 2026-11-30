// Ajax Online AJ_RGBCCT_CTRL — Smart Zigbee LED strip RGB+CCT
// Port of the zigbee-herdsman-converters definition (src/devices/ajax_online.ts, "AJ_RGBCCT_CTRL").

device(#{
    fingerprint: [
        #{ model_id: "TS0505B", manufacturer_name: "_TZ3210_hzy4rjz3" },
    ],
    model: "AJ_RGBCCT_CTRL",
    vendor: "Ajax Online",
    description: "Smart Zigbee LED strip RGB+CCT",

    extend: [
        tuya::light(#{ color: true, color_temp: #{ range: [153, 500] } }),
    ],
});
