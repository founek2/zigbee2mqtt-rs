// Philips 929003055201 — Hue Being
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003055201").

device(#{
    zigbee_model: ["929003055201"],
    model: "929003055201",
    vendor: "Philips",
    description: "Hue Being",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
