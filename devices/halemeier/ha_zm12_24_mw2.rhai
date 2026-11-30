// Halemeier HA-ZM12/24-mw2 — MultiWhite 1-channel smart receiver 12V
// Port of the zigbee-herdsman-converters definition (src/devices/halemeier.ts, "HA-ZM12/24-mw2").

device(#{
    zigbee_model: ["HA-ZM12/24-mw2"],
    model: "HA-ZM12/24-mw2",
    vendor: "Halemeier",
    description: "MultiWhite 1-channel smart receiver 12V",

    extend: [
        light(#{ color_temp: #{ range: [160, 450] } }),
    ],
});
