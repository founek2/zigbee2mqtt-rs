// Philips 7531609 — Hue Phoenix downlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "7531609").

device(#{
    zigbee_model: ["HML006"],
    model: "7531609",
    vendor: "Philips",
    description: "Hue Phoenix downlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
