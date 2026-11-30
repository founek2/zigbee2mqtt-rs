// Philips 9290024683 — Hue white ambiance A19 1100lm with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290024683").

device(#{
    zigbee_model: ["LTA010"],
    model: "9290024683",
    vendor: "Philips",
    description: "Hue white ambiance A19 1100lm with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
