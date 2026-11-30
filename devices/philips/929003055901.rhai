// Philips 929003055901 — Hue white ambiance bathroom ceiling light Adore with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003055901").

device(#{
    zigbee_model: ["929003055901", "929003055901_01", "929003055901_02", "929003055901_03"],
    model: "929003055901",
    vendor: "Philips",
    description: "Hue white ambiance bathroom ceiling light Adore with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
