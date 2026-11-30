// Philips 1741530P7 — Hue Lily outdoor spot light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "1741530P7").

device(#{
    zigbee_model: ["1741530P7", "1741430P7"],
    model: "1741530P7",
    vendor: "Philips",
    description: "Hue Lily outdoor spot light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
