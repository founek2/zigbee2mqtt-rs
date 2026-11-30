// ADEO ZBEK-32 — ENKI Inspire Extraflat D12
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "ZBEK-32").

device(#{
    zigbee_model: ["ZBEK-32"],
    model: "ZBEK-32",
    vendor: "ADEO",
    description: "ENKI Inspire Extraflat D12",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true, turns_off_at_brightness_1: true }),
    ],
});
