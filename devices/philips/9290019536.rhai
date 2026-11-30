// Philips 9290019536 — Hue white GU10
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290019536").

device(#{
    zigbee_model: ["LWG003"],
    model: "9290019536",
    vendor: "Philips",
    description: "Hue white GU10",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
