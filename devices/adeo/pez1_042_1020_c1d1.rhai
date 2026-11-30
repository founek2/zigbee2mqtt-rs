// ADEO PEZ1-042-1020-C1D1 — ENKI LEXMAN Gdansk
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "PEZ1-042-1020-C1D1").

device(#{
    zigbee_model: ["ZBEK-28"],
    model: "PEZ1-042-1020-C1D1",
    vendor: "ADEO",
    description: "ENKI LEXMAN Gdansk",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true, turns_off_at_brightness_1: true }),
    ],
});
