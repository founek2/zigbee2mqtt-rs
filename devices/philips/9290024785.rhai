// Philips 9290024785 — Hue White Ambinance G25 E26 Edison Filament Globe
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290024785").

device(#{
    zigbee_model: ["LTO004"],
    model: "9290024785",
    vendor: "Philips",
    description: "Hue White Ambinance G25 E26 Edison Filament Globe",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [222, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
