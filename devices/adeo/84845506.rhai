// ADEO 84845506 — ENKI LEXMAN Gdansk
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "84845506").

device(#{
    zigbee_model: ["ZBEK-27"],
    model: "84845506",
    vendor: "ADEO",
    description: "ENKI LEXMAN Gdansk",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true, turns_off_at_brightness_1: true }),
    ],
});
