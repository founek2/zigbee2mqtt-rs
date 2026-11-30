// Sylvania 73773 — SMART+ Flex XL RGBW strip
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "73773").

device(#{
    zigbee_model: ["Flex XL RGBW", "Flex RGBW Pro"],
    model: "73773",
    vendor: "Sylvania",
    description: "SMART+ Flex XL RGBW strip",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
