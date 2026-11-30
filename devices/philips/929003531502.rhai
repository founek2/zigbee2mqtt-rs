// Philips 929003531502 — Hue white ambiance ceiling white Enrave M with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003531502").

device(#{
    zigbee_model: ["929003531502"],
    model: "929003531502",
    vendor: "Philips",
    description: "Hue white ambiance ceiling white Enrave M with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
