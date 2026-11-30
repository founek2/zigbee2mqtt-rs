// Philips 1746230V7 — Hue Lily XL outdoor spot light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "1746230V7").

device(#{
    zigbee_model: ["1746230V7", "1746230P7"],
    model: "1746230V7",
    vendor: "Philips",
    description: "Hue Lily XL outdoor spot light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
