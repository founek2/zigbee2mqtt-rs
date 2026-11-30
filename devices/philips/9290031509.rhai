// Philips 9290031509 — Hue white PAR38 outdoor
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290031509").

device(#{
    zigbee_model: ["LWS003"],
    model: "9290031509",
    vendor: "Philips",
    description: "Hue white PAR38 outdoor",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
