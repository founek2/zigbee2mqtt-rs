// Philips 929003099301 — Hue Aurelle W 39,5 cm (White)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003099301").

device(#{
    zigbee_model: ["929003099301", "929003099302"],
    model: "929003099301",
    vendor: "Philips",
    description: "Hue Aurelle W 39,5 cm (White)",
    white_label: [
        #{ vendor: "Philips", model: "929003099302", description: "Hue Aurelle W 39,5 cm (White)", fingerprint: [#{ model_id: "929003099302" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
