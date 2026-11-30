// LEDVANCE 4058075208360 — SMART+ outdoor flex multicolor
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075208360").

device(#{
    zigbee_model: ["Outdoor FLEX RGBW Z3"],
    model: "4058075208360",
    vendor: "LEDVANCE",
    description: "SMART+ outdoor flex multicolor",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 526], startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
