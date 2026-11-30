// Philips 929003822901 — Hue Tento WA 29,1cm (White)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003822901").

device(#{
    zigbee_model: ["929003822901", "929003823101", "929003823301", "929003823001", "929003823201", "929003823401", "929003846001", "929003846101", "929003846401", "929003846501"],
    model: "929003822901",
    vendor: "Philips",
    description: "Hue Tento WA 29,1cm (White)",
    white_label: [
        #{ vendor: "Philips", model: "929003823101", description: "Hue Tento WA 42,1 cm (White)", fingerprint: [#{ model_id: "929003823101" }] },
        #{ vendor: "Philips", model: "929003823301", description: "Hue Tento WA 54,2 cm (White)", fingerprint: [#{ model_id: "929003823301" }] },
        #{ vendor: "Philips", model: "929003823001", description: "Hue Tento WA 29,1 cm (Black)", fingerprint: [#{ model_id: "929003823001" }] },
        #{ vendor: "Philips", model: "929003823201", description: "Hue Tento WA 42,1 cm (Black)", fingerprint: [#{ model_id: "929003823201" }] },
        #{ vendor: "Philips", model: "929003823401", description: "Hue Tento WA 54,2 cm (Black)", fingerprint: [#{ model_id: "929003823401" }] },
        #{ vendor: "Philips", model: "929003846001", description: "Hue Tento WA 29,5x29,5 cm (White)", fingerprint: [#{ model_id: "929003846001" }] },
        #{ vendor: "Philips", model: "929003846101", description: "Hue Tento WA 29,5x29,5 cm (Black)", fingerprint: [#{ model_id: "929003846101" }] },
        #{ vendor: "Philips", model: "929003846401", description: "Hue Tento WA 39,5x39,5 cm (White)", fingerprint: [#{ model_id: "929003846401" }] },
        #{ vendor: "Philips", model: "929003846501", description: "Hue Tento WA 39,5x39,5 cm (Black)", fingerprint: [#{ model_id: "929003846501" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 438] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
