// Philips 5047131P8 — Hue White ambiance Buckram single spotlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5047131P8").

device(#{
    zigbee_model: ["5047131P8"],
    model: "5047131P8",
    vendor: "Philips",
    description: "Hue White ambiance Buckram single spotlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
