// LEDVANCE AC25697 — SMART+ CLASSIC MULTICOLOUR 60 10W E27
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "AC25697").

device(#{
    zigbee_model: ["A60 RGBW Value II"],
    model: "AC25697",
    vendor: "LEDVANCE",
    description: "SMART+ CLASSIC MULTICOLOUR 60 10W E27",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 500], startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
