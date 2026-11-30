// Philips 9290018194 — Hue white BR30
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290018194").

device(#{
    zigbee_model: ["LWB022"],
    model: "9290018194",
    vendor: "Philips",
    description: "Hue white BR30",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
