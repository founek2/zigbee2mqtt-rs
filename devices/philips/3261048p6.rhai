// Philips 3261048P6 — Hue Being aluminium
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3261048P6").

device(#{
    zigbee_model: ["3261048P6", "929003053901"],
    model: "3261048P6",
    vendor: "Philips",
    description: "Hue Being aluminium",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
