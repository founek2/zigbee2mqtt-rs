// LEDVANCE 4058075729384 — SMART+ Indoor Flex multicolor RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075729384").

device(#{
    zigbee_model: ["FLEX RGBW T"],
    model: "4058075729384",
    vendor: "LEDVANCE",
    description: "SMART+ Indoor Flex multicolor RGBW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 526], startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
