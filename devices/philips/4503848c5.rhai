// Philips 4503848C5 — Hue white ambiance Muscari pendant light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4503848C5").

device(#{
    zigbee_model: ["LTD003"],
    model: "4503848C5",
    vendor: "Philips",
    description: "Hue white ambiance Muscari pendant light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
