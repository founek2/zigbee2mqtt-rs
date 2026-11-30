// LEDVANCE 4058075208391 — SMART+ lamp E27 RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075208391").

device(#{
    zigbee_model: ["A60S RGBW"],
    model: "4058075208391",
    vendor: "LEDVANCE",
    description: "SMART+ lamp E27 RGBW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
