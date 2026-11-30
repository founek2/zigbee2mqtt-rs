// Philips 929003054001 — Hue Wellness table lamp
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003054001").

device(#{
    zigbee_model: ["929003054001"],
    model: "929003054001",
    vendor: "Philips",
    description: "Hue Wellness table lamp",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
