// Philips 9290038549H — Hue white ambiance
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290038549H").

device(#{
    zigbee_model: ["LTA015"],
    model: "9290038549H",
    vendor: "Philips",
    description: "Hue white ambiance",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
