// Philips 929003056901 — Hue Struana 27W
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003056901").

device(#{
    zigbee_model: ["929003056901"],
    model: "929003056901",
    vendor: "Philips",
    description: "Hue Struana 27W",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
