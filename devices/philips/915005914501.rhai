// Philips 915005914501 — Hue Being Pendant aluminum
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005914501").

device(#{
    zigbee_model: ["915005914501"],
    model: "915005914501",
    vendor: "Philips",
    description: "Hue Being Pendant aluminum",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
