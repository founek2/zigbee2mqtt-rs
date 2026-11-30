// Philips 4033930P6 — Hue black ambiance suspension Fair
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4033930P6").

device(#{
    zigbee_model: ["4033930P6"],
    model: "4033930P6",
    vendor: "Philips",
    description: "Hue black ambiance suspension Fair",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
