// Philips 915005997601 — Hue Devere M white ambiance white & dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005997601").

device(#{
    zigbee_model: ["915005997601"],
    model: "915005997601",
    vendor: "Philips",
    description: "Hue Devere M white ambiance white & dimmer",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
