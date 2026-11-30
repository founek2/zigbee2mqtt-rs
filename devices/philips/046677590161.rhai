// Philips 046677590161 — Hue Play wall washer
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "046677590161").

device(#{
    zigbee_model: ["LGT009", "LGT010", "LGT012", "LGT016", "046677590161", "046677590130", "LGT011"],
    model: "046677590161",
    vendor: "Philips",
    description: "Hue Play wall washer",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
