// LEDVANCE AC33906 — SMART+ spot GU10 multicolor RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "AC33906").

device(#{
    zigbee_model: ["PAR16S RGBW"],
    model: "AC33906",
    vendor: "LEDVANCE",
    description: "SMART+ spot GU10 multicolor RGBW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
