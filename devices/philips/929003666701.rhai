// Philips 929003666701 — Hue white ambiance GU10 with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003666701").

device(#{
    zigbee_model: ["LTG005"],
    model: "929003666701",
    vendor: "Philips",
    description: "Hue white ambiance GU10 with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
