// Philips 92900244777 — Hue White Ambiance E27 ST64 filament bulb
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "92900244777").

device(#{
    zigbee_model: ["LTV001"],
    model: "92900244777",
    vendor: "Philips",
    description: "Hue White Ambiance E27 ST64 filament bulb",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [222, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
