// Sowilo DS L258 — Heimdall Pro 5 channel RGBWW controller
// Port of the zigbee-herdsman-converters definition (src/devices/sowilo.ts, "L258").

device(#{
    zigbee_model: ["L258"],
    model: "L258",
    vendor: "Sowilo DS",
    description: "Heimdall Pro 5 channel RGBWW controller",

    extend: [
        light(#{ color_temp: #{ range: [150, 575] }, color: #{ modes: ["xy", "hs"] }, turns_off_at_brightness_1: true }),
    ],
});
