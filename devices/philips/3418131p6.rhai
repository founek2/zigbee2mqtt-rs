// Philips 3418131P6 — Hue white ambiance Adore GU10 with Bluetooth (3 spots)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3418131P6").

device(#{
    zigbee_model: ["3418131P6", "929003056401", "929003056401_01", "929003056401_02", "929003056401_03"],
    model: "3418131P6",
    vendor: "Philips",
    description: "Hue white ambiance Adore GU10 with Bluetooth (3 spots)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
