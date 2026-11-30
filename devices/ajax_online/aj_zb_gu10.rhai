// Ajax Online AJ_ZB_GU10 — Smart Zigbee pro GU10 spotlight bulb
// Port of the zigbee-herdsman-converters definition (src/devices/ajax_online.ts, "AJ_ZB_GU10").

device(#{
    zigbee_model: ["AJ_ZB30_GU10", "AJ_ZB120_GU10"],
    model: "AJ_ZB_GU10",
    vendor: "Ajax Online",
    description: "Smart Zigbee pro GU10 spotlight bulb",

    extend: [
        light(#{ color_temp: #{ range: [158, 495] }, color: true, effect: false }),
    ],
});
