// Philips 046677551780 — Hue white filament Edison ST19 LED
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "046677551780").

device(#{
    zigbee_model: ["LWV002"],
    model: "046677551780",
    vendor: "Philips",
    description: "Hue white filament Edison ST19 LED",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
