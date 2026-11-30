// Philips 3417511P9 — Hue white ambiance bathroom recessed downlight Adore with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3417511P9").

device(#{
    zigbee_model: ["3417611P6", "3417511P9"],
    model: "3417511P9",
    vendor: "Philips",
    description: "Hue white ambiance bathroom recessed downlight Adore with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
