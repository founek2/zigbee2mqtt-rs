// RIBAG Licht Ribag Air O — Ribag Vertico Air Pendant Light
// Port of the zigbee-herdsman-converters definition (src/devices/ribag.ts, "Ribag Air O").

device(#{
    zigbee_model: ["Ribag Air O"],
    model: "Ribag Air O",
    vendor: "RIBAG Licht",
    description: "Ribag Vertico Air Pendant Light",
    omit_optional_level_and_color_params: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 500] } }),
    ],
});
