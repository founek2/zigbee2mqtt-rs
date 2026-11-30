// Philips 4090631U9 — Hue Flourish white and color ambiance pendant light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4090631U9").

device(#{
    zigbee_model: ["4090631U9"],
    model: "4090631U9",
    vendor: "Philips",
    description: "Hue Flourish white and color ambiance pendant light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
