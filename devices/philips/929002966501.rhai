// Philips 929002966501 — Hue White and Color Ambiance Surimu rectangle panel 30x120 cm
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002966501").

device(#{
    zigbee_model: ["929003598001", "929003598002", "929002966401", "929002966402", "929002966501", "929002966502", "929003598101", "929003598102"],
    model: "929002966501",
    vendor: "Philips",
    description: "Hue White and Color Ambiance Surimu rectangle panel 30x120 cm",
    white_label: [
        #{ vendor: "Philips", model: "929003598001", description: "Hue White and Color Ambiance Surimu square panel 30x30 cm", fingerprint: [#{ model_id: "929003598001" }] },
        #{ vendor: "Philips", model: "929003598002", description: "Hue White and Color Ambiance Surimu square panel 30x30 cm", fingerprint: [#{ model_id: "929003598002" }] },
        #{ vendor: "Philips", model: "929002966401", description: "Hue White and Color Ambiance Surimu square panel 60x60 cm", fingerprint: [#{ model_id: "929002966401" }] },
        #{ vendor: "Philips", model: "929002966402", description: "Hue White and Color Ambiance Surimu sqaure panel 60x60 cm", fingerprint: [#{ model_id: "929002966402" }] },
        #{ vendor: "Philips", model: "929002966502", description: "Hue White and Color Ambiance Surimu rectangle panel 30x120 cm", fingerprint: [#{ model_id: "929002966502" }] },
        #{ vendor: "Philips", model: "929003598101", description: "Hue White and Color Ambiance Surimu round panel", fingerprint: [#{ model_id: "929003598101" }] },
        #{ vendor: "Philips", model: "929003598102", description: "Hue White and Color Ambiance Surimu round panel", fingerprint: [#{ model_id: "929003598102" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
