// Philips 8719514338524 — Hue white ambiance Pillar spotlight with Bluetooth (black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514338524").

device(#{
    zigbee_model: ["929003046901"],
    model: "8719514338524",
    vendor: "Philips",
    description: "Hue white ambiance Pillar spotlight with Bluetooth (black)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
