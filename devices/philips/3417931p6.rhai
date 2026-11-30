// Philips 3417931P6 — Hue white ambiance Adore GU10 with Bluetooth (2 spots)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3417931P6").

device(#{
    zigbee_model: ["3417931P6", "929003056201", "929003056201_01", "929003056201_02"],
    model: "3417931P6",
    vendor: "Philips",
    description: "Hue white ambiance Adore GU10 with Bluetooth (2 spots)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
