// Philips 3418411P6 — Hue white ambiance bathroom ceiling light Adore with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3418411P6").

device(#{
    zigbee_model: ["3418411P6"],
    model: "3418411P6",
    vendor: "Philips",
    description: "Hue white ambiance bathroom ceiling light Adore with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
