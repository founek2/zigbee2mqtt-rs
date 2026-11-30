// OSRAM 4058075036185 — Outdoor Flex RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "4058075036185").

device(#{
    zigbee_model: ["LIGHTIFY Outdoor Flex RGBW", "LIGHTIFY FLEX OUTDOOR RGBW", "Flex Outdoor RGBW"],
    model: "4058075036185",
    vendor: "OSRAM",
    description: "Outdoor Flex RGBW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
