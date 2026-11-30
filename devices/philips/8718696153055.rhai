// Philips 8718696153055 — Hue white table light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8718696153055").

device(#{
    zigbee_model: ["LDD001"],
    model: "8718696153055",
    vendor: "Philips",
    description: "Hue white table light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
