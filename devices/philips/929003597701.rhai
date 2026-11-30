// Philips 929003597701 — Hue white ambiance Aurelle square panel light 120x30
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003597701").

device(#{
    zigbee_model: ["929003597701", "929003099102"],
    model: "929003597701",
    vendor: "Philips",
    description: "Hue white ambiance Aurelle square panel light 120x30",
    white_label: [
        #{ vendor: "Philips", model: "929003099102", description: "Hue white ambiance Aurelle square panel light 120x30", fingerprint: [#{ model_id: "929003099102" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
