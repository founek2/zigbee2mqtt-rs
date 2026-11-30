// LEDVANCE 74746 — LEDVANCE 74746 Sylvania smart+ Zigbee dimmable edge-lit panel
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "74746").

device(#{
    zigbee_model: ["Panel Light 2x2 TW"],
    model: "74746",
    vendor: "LEDVANCE",
    description: "LEDVANCE 74746 Sylvania smart+ Zigbee dimmable edge-lit panel",

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [200, 370], startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
