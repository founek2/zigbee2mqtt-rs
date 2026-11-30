// Philips 3261031P6 — Hue Being white (EU)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3261031P6").

device(#{
    zigbee_model: ["3261031P6", "929003055001", "929003055101", "929003777201"],
    model: "3261031P6",
    vendor: "Philips",
    description: "Hue Being white (EU)",
    white_label: [
        #{ vendor: "Philips", model: "929003777201", description: "Hue Being white (US)", fingerprint: [#{ model_id: "929003777201" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
