// LEDVANCE 4058075729049 — SMART+ lamp B22D RGBTW
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075729049").

device(#{
    zigbee_model: ["A60 RGBW B22D T"],
    model: "4058075729049",
    vendor: "LEDVANCE",
    description: "SMART+ lamp B22D RGBTW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
