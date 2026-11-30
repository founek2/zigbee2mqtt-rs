// Philips 929003823501 — Hue Tento WCA 29,1cm (White)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003823501").

device(#{
    zigbee_model: ["929003823501", "929003823701", "929003823901", "929003823601", "929003823801", "929003824001", "929003846201", "929003846301", "929003846601", "929003846701"],
    model: "929003823501",
    vendor: "Philips",
    description: "Hue Tento WCA 29,1cm (White)",
    white_label: [
        #{ vendor: "Philips", model: "929003823701", description: "Hue Tento WCA 42,1 cm (White)", fingerprint: [#{ model_id: "929003823701" }] },
        #{ vendor: "Philips", model: "929003823901", description: "Hue Tento WCA 54,2 cm (White)", fingerprint: [#{ model_id: "929003823901" }] },
        #{ vendor: "Philips", model: "929003823601", description: "Hue Tento WCA 29,1 cm (Black)", fingerprint: [#{ model_id: "929003823601" }] },
        #{ vendor: "Philips", model: "929003823801", description: "Hue Tento WCA 42,1 cm (Black)", fingerprint: [#{ model_id: "929003823801" }] },
        #{ vendor: "Philips", model: "929003824001", description: "Hue Tento WCA 54,2 cm (Black)", fingerprint: [#{ model_id: "929003824001" }] },
        #{ vendor: "Philips", model: "929003846201", description: "Hue Tento WCA 29,5x29,5 cm (White)", fingerprint: [#{ model_id: "929003846201" }] },
        #{ vendor: "Philips", model: "929003846301", description: "Hue Tento WCA 29,5x29,5 cm (Black)", fingerprint: [#{ model_id: "929003846301" }] },
        #{ vendor: "Philips", model: "929003846601", description: "Hue Tento WCA 39,5x39,5 cm (White)", fingerprint: [#{ model_id: "929003846601" }] },
        #{ vendor: "Philips", model: "929003846701", description: "Hue Tento WCA 39,5x39,5 cm (Black)", fingerprint: [#{ model_id: "929003846701" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
