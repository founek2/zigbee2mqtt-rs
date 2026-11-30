// ADEO IC-CDZFB2AC004HA-MZN — ENKI LEXMAN E14 LED white
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "IC-CDZFB2AC004HA-MZN").

device(#{
    zigbee_model: ["ZBEK-10"],
    model: "IC-CDZFB2AC004HA-MZN",
    vendor: "ADEO",
    description: "ENKI LEXMAN E14 LED white",

    extend: [
        light(#{ color_temp: #{ range: [153, 454] }, turns_off_at_brightness_1: true }),
    ],
});
