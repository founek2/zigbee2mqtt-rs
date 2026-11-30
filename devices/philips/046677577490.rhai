// Philips 046677577490 — Hue Lightguide E26/E27 Triangle 500lm
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "046677577490").

device(#{
    zigbee_model: ["LCY002", "046677577490", "LCY001"],
    model: "046677577490",
    vendor: "Philips",
    description: "Hue Lightguide E26/E27 Triangle 500lm",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
