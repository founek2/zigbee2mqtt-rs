// OSRAM 4052899926110 — Flex RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "4052899926110").

device(#{
    zigbee_model: ["Flex RGBW", "LIGHTIFY Indoor Flex RGBW", "LIGHTIFY Flex RGBW"],
    model: "4052899926110",
    vendor: "OSRAM",
    description: "Flex RGBW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [125, 666], startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
