// Philips 929003597702 — Hue Aurelle Panel White Ambiance
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003597702").

device(#{
    zigbee_model: ["929003597702"],
    model: "929003597702",
    vendor: "Philips",
    description: "Hue Aurelle Panel White Ambiance",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
