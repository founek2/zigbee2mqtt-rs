// Philips 1746630P7 — Hue White and Colour Ambiance Amarant linear outdoor light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "1746630P7").

device(#{
    zigbee_model: ["1746630P7"],
    model: "1746630P7",
    vendor: "Philips",
    description: "Hue White and Colour Ambiance Amarant linear outdoor light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
