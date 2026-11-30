// Philips 929003596001 — Hue filament A60 550lm E26
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003596001").

device(#{
    zigbee_model: ["LTA013"],
    model: "929003596001",
    vendor: "Philips",
    description: "Hue filament A60 550lm E26",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [222, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
