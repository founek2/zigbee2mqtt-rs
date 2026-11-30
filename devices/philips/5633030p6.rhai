// Philips 5633030P6 — Hue White ambiance Pillar spotlamp
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5633030P6").

device(#{
    zigbee_model: ["5633030P6", "929003046501", "929003811201"],
    model: "5633030P6",
    vendor: "Philips",
    description: "Hue White ambiance Pillar spotlamp",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
