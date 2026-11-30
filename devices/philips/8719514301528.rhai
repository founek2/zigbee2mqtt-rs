// Philips 8719514301528 — Hue Filament White Ambiance ST72 B22 LED warm-to-cool
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514301528").

device(#{
    zigbee_model: ["LTV003"],
    model: "8719514301528",
    vendor: "Philips",
    description: "Hue Filament White Ambiance ST72 B22 LED warm-to-cool",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [222, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
