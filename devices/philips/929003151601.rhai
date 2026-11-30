// Philips 929003151601 — Hue Lightguide E26 Globe G30 500lm
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003151601").

device(#{
    zigbee_model: ["LCO003"],
    model: "929003151601",
    vendor: "Philips",
    description: "Hue Lightguide E26 Globe G30 500lm",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
