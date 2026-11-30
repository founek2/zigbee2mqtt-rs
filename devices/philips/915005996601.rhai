// Philips 915005996601 — Hue white ambiance ceiling white Enrave M with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005996601").

device(#{
    zigbee_model: ["915005996601"],
    model: "915005996601",
    vendor: "Philips",
    description: "Hue white ambiance ceiling white Enrave M with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
