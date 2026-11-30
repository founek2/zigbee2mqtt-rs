// LEDVANCE 4058075729360 — SMART+ Outdoor Flex multicolor RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075729360").

device(#{
    zigbee_model: ["OUTDOOR FLEX RGBW T"],
    model: "4058075729360",
    vendor: "LEDVANCE",
    description: "SMART+ Outdoor Flex multicolor RGBW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 526], startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
