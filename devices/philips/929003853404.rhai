// Philips 929003853404 — Hue white ambiance and color 810lm A60 E27
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003853404").

device(#{
    zigbee_model: ["LCA010", "LCA013", "LCA014"],
    model: "929003853404",
    vendor: "Philips",
    description: "Hue white ambiance and color 810lm A60 E27",
    white_label: [
        #{ vendor: "Philips", model: "929003853701", description: "Hue white ambiance and color 806lm A19 E26", fingerprint: [#{ model_id: "LCA013" }] },
        #{ vendor: "Philips", model: "929003853803", description: "Hue white ambiance and color 1100lm A19 E26", fingerprint: [#{ model_id: "LCA014" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
