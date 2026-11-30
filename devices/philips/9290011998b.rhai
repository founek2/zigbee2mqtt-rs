// Philips 9290011998B — Hue white ambiance E26
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290011998B").

device(#{
    zigbee_model: ["LTW015"],
    model: "9290011998B",
    vendor: "Philips",
    description: "Hue white ambiance E26",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
