// Philips 046677803087 — Hue White ambiance Cher ceiling light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "046677803087").

device(#{
    zigbee_model: ["4096730U9"],
    model: "046677803087",
    vendor: "Philips",
    description: "Hue White ambiance Cher ceiling light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
