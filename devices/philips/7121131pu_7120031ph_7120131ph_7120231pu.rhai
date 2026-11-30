// Philips 7121131PU/7120031PH/7120131PH/7120231PU — Hue Beyond white and color ambiance suspension/ceiling/table lamp
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "7121131PU/7120031PH/7120131PH/7120231PU").

device(#{
    zigbee_model: ["LLM001"],
    model: "7121131PU/7120031PH/7120131PH/7120231PU",
    vendor: "Philips",
    description: "Hue Beyond white and color ambiance suspension/ceiling/table lamp",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
