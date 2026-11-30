// LEDVANCE 4058075208353 — SMART+ gardenpole multicolour
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075208353").

device(#{
    zigbee_model: ["Gardenpole Mini RGBW Z3"],
    model: "4058075208353",
    vendor: "LEDVANCE",
    description: "SMART+ gardenpole multicolour",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 526], startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
