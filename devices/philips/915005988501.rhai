// Philips 915005988501 — Play gradient light tube large
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005988501").

device(#{
    zigbee_model: ["915005988501"],
    model: "915005988501",
    vendor: "Philips",
    description: "Play gradient light tube large",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
