// Philips 8718696170625 — Hue Fuzo outdoor wall light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8718696170625").

device(#{
    zigbee_model: ["1744530P7", "1744630P7", "1744430P7", "1744730P7"],
    model: "8718696170625",
    vendor: "Philips",
    description: "Hue Fuzo outdoor wall light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
