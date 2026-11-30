// Philips 915005987901 — Hue Gradient light tube compact
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005987901").

device(#{
    zigbee_model: ["915005987901"],
    model: "915005987901",
    vendor: "Philips",
    description: "Hue Gradient light tube compact",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
