// Philips 9290029808 — Hue white filament Edison ST23 E26 LED warm-to-cool
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290029808").

device(#{
    zigbee_model: ["LTV005"],
    model: "9290029808",
    vendor: "Philips",
    description: "Hue white filament Edison ST23 E26 LED warm-to-cool",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [222, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
