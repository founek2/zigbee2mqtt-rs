// Philips 929003054801 — Hue white ambiance suspension Amaze with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003054801").

device(#{
    zigbee_model: ["929003054801"],
    model: "929003054801",
    vendor: "Philips",
    description: "Hue white ambiance suspension Amaze with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
