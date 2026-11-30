// Philips 5047131P9 — Hue White ambiance Buckram single spotlight with bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5047131P9").

device(#{
    zigbee_model: ["5047131P9", "5047131P6"],
    model: "5047131P9",
    vendor: "Philips",
    description: "Hue White ambiance Buckram single spotlight with bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
