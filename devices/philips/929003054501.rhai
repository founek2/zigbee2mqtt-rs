// Philips 929003054501 — Hue white ambiance Fair ceiling with Bluetooth (white)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003054501").

device(#{
    zigbee_model: ["929003054501"],
    model: "929003054501",
    vendor: "Philips",
    description: "Hue white ambiance Fair ceiling with Bluetooth (white)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
