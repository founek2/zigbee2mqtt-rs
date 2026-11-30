// Philips 929003596101 — Hue Filament Edison bulb ST64 550lm E26
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003596101").

device(#{
    zigbee_model: ["LTV006"],
    model: "929003596101",
    vendor: "Philips",
    description: "Hue Filament Edison bulb ST64 550lm E26",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [222, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
