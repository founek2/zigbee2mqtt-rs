// Sylvania 73741 — LIGHTIFY LED adjustable color RT 5/6
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "73741").

device(#{
    zigbee_model: ["RT RGBW"],
    model: "73741",
    vendor: "Sylvania",
    description: "LIGHTIFY LED adjustable color RT 5/6",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
