// Philips 3261030P7 — Hue Being
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3261030P7").

device(#{
    zigbee_model: ["LTC001"],
    model: "3261030P7",
    vendor: "Philips",
    description: "Hue Being",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
