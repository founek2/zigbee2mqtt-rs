// Philips 929004608001 — Hue OmniGlow lightstrip (3m)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004608001").

device(#{
    zigbee_model: ["929004608001", "929004608003", "929004608004", "929004608101", "929004608103", "929004608201"],
    model: "929004608001",
    vendor: "Philips",
    description: "Hue OmniGlow lightstrip (3m)",
    white_label: [
        #{ vendor: "Philips", model: "929004608003", description: "Hue OmniGlow lightstrip AU (3m)", fingerprint: [#{ model_id: "929004608003" }] },
        #{ vendor: "Philips", model: "929004608004", description: "Hue OmniGlow lightstrip US (10ft)", fingerprint: [#{ model_id: "929004608004" }] },
        #{ vendor: "Philips", model: "929004608101", description: "Hue OmniGlow lightstrip (5m)", fingerprint: [#{ model_id: "929004608101" }] },
        #{ vendor: "Philips", model: "929004608103", description: "Hue OmniGlow lightstrip AU (5m)", fingerprint: [#{ model_id: "929004608103" }] },
        #{ vendor: "Philips", model: "929004608201", description: "Hue OmniGlow lightstrip (10m)", fingerprint: [#{ model_id: "929004608201" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
