// Philips 17436/30/P7 — Hue Welcome white flood light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "17436/30/P7").

device(#{
    zigbee_model: ["1743630P7", "1743630V7"],
    model: "17436/30/P7",
    vendor: "Philips",
    description: "Hue Welcome white flood light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
