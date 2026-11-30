// Philips 929003822701 — Hue Tento W 29.1 cm (White)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003822701").

device(#{
    zigbee_model: ["929003822701", "929003822801", "929003845801", "929003845901"],
    model: "929003822701",
    vendor: "Philips",
    description: "Hue Tento W 29.1 cm (White)",
    white_label: [
        #{ vendor: "Philips", model: "929003822801", description: "Hue Tento W 29,1 cm (Black)", fingerprint: [#{ model_id: "929003822801" }] },
        #{ vendor: "Philips", model: "929003845801", description: "Hue Tento W 29,5x29,5 cm (White)", fingerprint: [#{ model_id: "929003845801" }] },
        #{ vendor: "Philips", model: "929003845901", description: "Hue Tento W 29,5x29,5 cm (Black)", fingerprint: [#{ model_id: "929003845901" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
