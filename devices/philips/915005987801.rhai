// Philips 915005987801 — Hue white and color ambiance gradient Signe floor lamp (black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005987801").

device(#{
    zigbee_model: ["915005987801"],
    model: "915005987801",
    vendor: "Philips",
    description: "Hue white and color ambiance gradient Signe floor lamp (black)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
