// Philips 5062231P7 — Hue white and color ambience Argenta spot white (2 spots)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5062231P7").

device(#{
    zigbee_model: ["5062231P7", "929003808001_01", "929003808001_02"],
    model: "5062231P7",
    vendor: "Philips",
    description: "Hue white and color ambience Argenta spot white (2 spots)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
