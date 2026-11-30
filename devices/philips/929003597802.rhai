// Philips 929003597802 — Hue black ambiance Aurelle square panel light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003597802").

device(#{
    zigbee_model: ["929003597802", "929003597602"],
    model: "929003597802",
    vendor: "Philips",
    description: "Hue black ambiance Aurelle square panel light",
    white_label: [
        #{ vendor: "Philips", model: "929003597602", description: "Hue black ambiance Aurelle square panel light 60x60", fingerprint: [#{ model_id: "929003597602" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
