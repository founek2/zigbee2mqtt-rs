// Philips 9290022267 — Hue white ambiance E26 with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290022267").

device(#{
    zigbee_model: ["LTA003"],
    model: "9290022267",
    vendor: "Philips",
    description: "Hue white ambiance E26 with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
