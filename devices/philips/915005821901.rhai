// Philips 915005821901 — Philips Hue Go White and Color
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005821901").

device(#{
    zigbee_model: ["915005821901"],
    model: "915005821901",
    vendor: "Philips",
    description: "Philips Hue Go White and Color",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
