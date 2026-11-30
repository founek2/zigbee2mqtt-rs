// Philips 046677476816 — Hue white PAR38 outdoor
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "046677476816").

device(#{
    zigbee_model: ["LWB015"],
    model: "046677476816",
    vendor: "Philips",
    description: "Hue white PAR38 outdoor",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
