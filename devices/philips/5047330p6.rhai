// Philips 5047330P6 — Hue white and color ambience Argenta spot black (3 spots)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5047330P6").

device(#{
    zigbee_model: ["5047330P6"],
    model: "5047330P6",
    vendor: "Philips",
    description: "Hue white and color ambience Argenta spot black (3 spots)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
