// Philips 046677584719 — Hue White ambiance GU10 - smart spotlight 
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "046677584719").

device(#{
    zigbee_model: ["LTG006", "929003807801"],
    model: "046677584719",
    vendor: "Philips",
    description: "Hue White ambiance GU10 - smart spotlight ",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
