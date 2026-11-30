// Ajax Online ZB_A60_RGBCW — Smart Zigbee pro 12W A60 RGBCW bulb
// Port of the zigbee-herdsman-converters definition (src/devices/ajax_online.ts, "ZB_A60_RGBCW").

device(#{
    zigbee_model: ["ZB_A60_RGBCW"],
    model: "ZB_A60_RGBCW",
    vendor: "Ajax Online",
    description: "Smart Zigbee pro 12W A60 RGBCW bulb",

    extend: [
        light(#{ color_temp: #{ range: [153, 500] }, color: true }),
    ],
});
