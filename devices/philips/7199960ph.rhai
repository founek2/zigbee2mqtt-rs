// Philips 7199960PH — Hue Iris
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "7199960PH").

device(#{
    zigbee_model: ["LLC010"],
    model: "7199960PH",
    vendor: "Philips",
    description: "Hue Iris",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
