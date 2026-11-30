// Philips 8718696598283 — Hue white ambiance GU10
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8718696598283").

device(#{
    zigbee_model: ["LTW013"],
    model: "8718696598283",
    vendor: "Philips",
    description: "Hue white ambiance GU10",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
