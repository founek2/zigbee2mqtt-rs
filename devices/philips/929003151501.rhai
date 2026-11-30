// Philips 929003151501 — Hue Lightguide E27 Edison ST72 500lm
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003151501").

device(#{
    zigbee_model: ["LCV001"],
    model: "929003151501",
    vendor: "Philips",
    description: "Hue Lightguide E27 Edison ST72 500lm",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
