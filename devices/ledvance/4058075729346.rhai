// LEDVANCE 4058075729346 — SMART+ Gardenpole 5P Multicolor
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075729346").

device(#{
    zigbee_model: ["GARDENPOLE RGBW T"],
    model: "4058075729346",
    vendor: "LEDVANCE",
    description: "SMART+ Gardenpole 5P Multicolor",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
