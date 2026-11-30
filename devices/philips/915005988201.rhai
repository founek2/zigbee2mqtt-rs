// Philips 915005988201 — Hue Gradient light tube large black EU
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005988201").

device(#{
    zigbee_model: ["915005988201"],
    model: "915005988201",
    vendor: "Philips",
    description: "Hue Gradient light tube large black EU",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
