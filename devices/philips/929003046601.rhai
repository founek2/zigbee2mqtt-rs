// Philips 929003046601 — Philips Hue white ambiance pillar double spot (2 spot) with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003046601").

device(#{
    zigbee_model: ["929003046601_01", "929003046601_02", "929003811401_01", "929003811401_02"],
    model: "929003046601",
    vendor: "Philips",
    description: "Philips Hue white ambiance pillar double spot (2 spot) with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
