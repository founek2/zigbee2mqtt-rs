// Philips 929003151701 — Hue Lightguide E26 Globe Large G40 500lm
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003151701").

device(#{
    zigbee_model: ["LCO006"],
    model: "929003151701",
    vendor: "Philips",
    description: "Hue Lightguide E26 Globe Large G40 500lm",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
