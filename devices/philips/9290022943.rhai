// Philips 9290022943 — Hue white E12
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290022943").

device(#{
    zigbee_model: ["LTE001"],
    model: "9290022943",
    vendor: "Philips",
    description: "Hue white E12",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
