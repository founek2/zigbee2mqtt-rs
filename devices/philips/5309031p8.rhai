// Philips 5309031P8 — Hue White ambiance Runner spot white (1 spot)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5309031P8").

device(#{
    zigbee_model: ["929003046001", "929003045801"],
    model: "5309031P8",
    vendor: "Philips",
    description: "Hue White ambiance Runner spot white (1 spot)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
