// Philips 3261030P6 — Hue Being black
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3261030P6").

device(#{
    zigbee_model: ["3261030P6"],
    model: "3261030P6",
    vendor: "Philips",
    description: "Hue Being black",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
