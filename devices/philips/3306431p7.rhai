// Philips 3306431P7 — Hue Struana
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3306431P7").

device(#{
    zigbee_model: ["LTC012"],
    model: "3306431P7",
    vendor: "Philips",
    description: "Hue Struana",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
