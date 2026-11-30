// Sylvania 75564 — Smart+ adjustable white and full color bulb A19
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "75564").

device(#{
    zigbee_model: ["A19 G2 RGBW"],
    model: "75564",
    vendor: "Sylvania",
    description: "Smart+ adjustable white and full color bulb A19",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [142, 555], startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
