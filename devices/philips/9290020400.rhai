// Philips 9290020400 — Hue White E17 470 lumen
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290020400").

device(#{
    zigbee_model: ["LWE003"],
    model: "9290020400",
    vendor: "Philips",
    description: "Hue White E17 470 lumen",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
