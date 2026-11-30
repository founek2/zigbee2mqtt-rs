// Philips 4100448U9 — Hue Being
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4100448U9").

device(#{
    zigbee_model: ["4100448U9"],
    model: "4100448U9",
    vendor: "Philips",
    description: "Hue Being",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
