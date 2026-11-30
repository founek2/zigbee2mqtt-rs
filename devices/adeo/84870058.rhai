// ADEO 84870058 — ENKI LEXMAN Extraflat 225 
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "84870058").

device(#{
    zigbee_model: ["ZBEK-34"],
    model: "84870058",
    vendor: "ADEO",
    description: "ENKI LEXMAN Extraflat 225 ",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true, turns_off_at_brightness_1: true }),
    ],
});
