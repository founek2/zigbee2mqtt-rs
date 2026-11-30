// Philips 8718696126523 — Hue Phoenix ceiling light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8718696126523").

device(#{
    zigbee_model: ["LLM010", "LLM012"],
    model: "8718696126523",
    vendor: "Philips",
    description: "Hue Phoenix ceiling light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [154, 455] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
