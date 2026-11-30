// Philips 3216431P6 — Hue Aurelle
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3216431P6").

device(#{
    zigbee_model: ["3216431P6"],
    model: "3216431P6",
    vendor: "Philips",
    description: "Hue Aurelle",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
