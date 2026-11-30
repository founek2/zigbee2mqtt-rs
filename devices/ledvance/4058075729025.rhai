// LEDVANCE 4058075729025 — SMART+ lamp E27 RGBTW
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075729025").

device(#{
    zigbee_model: ["A60 RGBW T"],
    model: "4058075729025",
    vendor: "LEDVANCE",
    description: "SMART+ lamp E27 RGBTW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: true, color_temp: #{ range: [153, 370], startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
