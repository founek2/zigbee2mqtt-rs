// LEDVANCE SMARTZBA60RGBW — SMART+ lamp B22D RGBTW
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "SMARTZBA60RGBW").

device(#{
    zigbee_model: ["CLA60 RGBW JP"],
    model: "SMARTZBA60RGBW",
    vendor: "LEDVANCE",
    description: "SMART+ lamp B22D RGBTW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 526], startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
