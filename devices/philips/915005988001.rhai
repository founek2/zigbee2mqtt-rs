// Philips 915005988001 — Hue Gradient light tube compact black
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005988001").

device(#{
    zigbee_model: ["915005988001"],
    model: "915005988001",
    vendor: "Philips",
    description: "Hue Gradient light tube compact black",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
