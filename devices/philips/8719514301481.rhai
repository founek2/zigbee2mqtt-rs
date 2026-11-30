// Philips 8719514301481 — Hue Filament Globe Ambiance E27
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514301481").

device(#{
    zigbee_model: ["LTO001"],
    model: "8719514301481",
    vendor: "Philips",
    description: "Hue Filament Globe Ambiance E27",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [222, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
