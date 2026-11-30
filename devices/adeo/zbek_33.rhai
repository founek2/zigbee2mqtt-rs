// ADEO ZBEK-33 — ENKI Inspire Extraflat 2400Lumens
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "ZBEK-33").

device(#{
    zigbee_model: ["ZBEK-33"],
    model: "ZBEK-33",
    vendor: "ADEO",
    description: "ENKI Inspire Extraflat 2400Lumens",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true, turns_off_at_brightness_1: true }),
    ],
});
