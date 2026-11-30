// Philips 5047430P6 — Hue White ambiance Buckram quadruple spotlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5047430P6").

device(#{
    zigbee_model: ["5047430P6"],
    model: "5047430P6",
    vendor: "Philips",
    description: "Hue White ambiance Buckram quadruple spotlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
