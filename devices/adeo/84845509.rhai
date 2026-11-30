// ADEO 84845509 — ENKI LEXMAN Gdansk LED panel
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "84845509").

device(#{
    zigbee_model: ["ZBEK-29"],
    model: "84845509",
    vendor: "ADEO",
    description: "ENKI LEXMAN Gdansk LED panel",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true, turns_off_at_brightness_1: true }),
    ],
});
