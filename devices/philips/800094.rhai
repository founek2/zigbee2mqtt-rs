// Philips 800094 — Hue Phoenix dimmable LED smart pendant light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "800094").

device(#{
    zigbee_model: ["LLM011"],
    model: "800094",
    vendor: "Philips",
    description: "Hue Phoenix dimmable LED smart pendant light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
