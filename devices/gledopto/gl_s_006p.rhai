// Gledopto GL-S-006P — Zigbee GU10 LED lamp
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-S-006P").

device(#{
    zigbee_model: ["GL-S-006P"],
    model: "GL-S-006P",
    vendor: "Gledopto",
    description: "Zigbee GU10 LED lamp",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: true, color_temp: #{ range: [158, 495] }, color: #{ modes: ["xy", "hs"] }, turns_off_at_brightness_1: true }),
    ],
});
