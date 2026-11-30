// Philips 929002335105 — Hue white ambiance E26 1600lm with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002335105").

device(#{
    zigbee_model: ["LTA012"],
    model: "929002335105",
    vendor: "Philips",
    description: "Hue white ambiance E26 1600lm with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
