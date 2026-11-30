// ADEO 84870054 — ENKI LEXMAN Extraflat 85
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "84870054").

device(#{
    zigbee_model: ["ZBEK-31"],
    model: "84870054",
    vendor: "ADEO",
    description: "ENKI LEXMAN Extraflat 85",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true, turns_off_at_brightness_1: true }),
    ],
});
