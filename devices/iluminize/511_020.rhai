// Iluminize 511.020 — Zigbee 3.0 LED controller multi 4 - 5A, CCT WW/CW LED
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "511.020").

device(#{
    zigbee_model: ["511.020"],
    model: "511.020",
    vendor: "Iluminize",
    description: "Zigbee 3.0 LED controller multi 4 - 5A, CCT WW/CW LED",

    extend: [
        light(#{ color_temp: #{ range: [155, 450] } }),
    ],
});
