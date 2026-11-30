// Philips 4096730P6 — Hue Cher ceiling light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4096730P6").

device(#{
    zigbee_model: ["4096730P6", "929003055601"],
    model: "4096730P6",
    vendor: "Philips",
    description: "Hue Cher ceiling light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
