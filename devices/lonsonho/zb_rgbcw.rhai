// Lonsonho ZB-RGBCW — Zigbee 3.0 LED-bulb, RGBW LED
// Port of the zigbee-herdsman-converters definition (src/devices/lonsonho.ts, "ZB-RGBCW").

device(#{
    zigbee_model: ["ZB-RGBCW"],
    fingerprint: [
        #{ model_id: "ZB-CL01", manufacturer_name: "eWeLight" },
        #{ model_id: "ZB-CL01", manufacturer_name: "eWeLink" },
        #{ model_id: "ZB-CL02", manufacturer_name: "eWeLight" },
        #{ model_id: "ZB-CL01", manufacturer_name: "eWeLi\u0001\u0000\u0010" },
        #{ model_id: "Z102LG03-1", manufacturer_name: "eWeLink" },
    ],
    model: "ZB-RGBCW",
    vendor: "Lonsonho",
    description: "Zigbee 3.0 LED-bulb, RGBW LED",

    extend: [
        light(#{ color_temp: #{ range: [153, 500], startup: false }, color: true, effect: false, power_on_behavior: false }),
    ],

    configure: [
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genLevelCtrl", "currentLevel", 1, 3600, 1, #{ endpoint: 1 }),
    ],
});
