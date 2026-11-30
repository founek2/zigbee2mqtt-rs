// Ajax Online AJ_ZIGPROA60 — Smart Zigbee pro 12W A60 bulb
// Port of the zigbee-herdsman-converters definition (src/devices/ajax_online.ts, "AJ_ZIGPROA60").

device(#{
    zigbee_model: ["AJ_ZBPROA60", "AJ_ZBPROA6"],
    model: "AJ_ZIGPROA60",
    vendor: "Ajax Online",
    description: "Smart Zigbee pro 12W A60 bulb",

    extend: [
        light(#{ color_temp: #{ range: [158, 495] }, color: true, turns_off_at_brightness_1: true }),
    ],
});
