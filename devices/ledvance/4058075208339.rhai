// LEDVANCE 4058075208339 — Flex 3P multicolor
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075208339").

device(#{
    zigbee_model: ["FLEX RGBW Z3"],
    model: "4058075208339",
    vendor: "LEDVANCE",
    description: "Flex 3P multicolor",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
