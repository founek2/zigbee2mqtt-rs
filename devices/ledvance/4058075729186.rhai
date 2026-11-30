// LEDVANCE 4058075729186 — SMART+ Spot PAR16 28 GU10 Multicolor
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075729186").

device(#{
    zigbee_model: ["PAR16 RGBW T"],
    model: "4058075729186",
    vendor: "LEDVANCE",
    description: "SMART+ Spot PAR16 28 GU10 Multicolor",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
