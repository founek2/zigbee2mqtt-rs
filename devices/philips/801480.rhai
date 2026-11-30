// Philips 801480 — Hue white ambiance 4" retrofit recessed downlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "801480").

device(#{
    zigbee_model: ["LTD004"],
    model: "801480",
    vendor: "Philips",
    description: "Hue white ambiance 4\" retrofit recessed downlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
