// Sylvania 73739 — LIGHTIFY LED RGBW BR30
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "73739").

device(#{
    zigbee_model: ["LIGHTIFY BR RGBW", "BR30 RGBW"],
    model: "73739",
    vendor: "Sylvania",
    description: "LIGHTIFY LED RGBW BR30",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
