// Philips 915005914601 — Hue Being Pendant
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005914601").

device(#{
    zigbee_model: ["915005914601", "915005914701"],
    model: "915005914601",
    vendor: "Philips",
    description: "Hue Being Pendant",
    white_label: [
        #{ vendor: "Philips", model: "915005914701", description: "Hue Being Pendant", fingerprint: [#{ model_id: "915005914701" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
