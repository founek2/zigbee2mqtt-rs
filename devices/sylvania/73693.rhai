// Sylvania 73693 — LIGHTIFY LED RGBW A19
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "73693").

device(#{
    zigbee_model: ["LIGHTIFY A19 RGBW", "A19 RGBW"],
    model: "73693",
    vendor: "Sylvania",
    description: "LIGHTIFY LED RGBW A19",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
