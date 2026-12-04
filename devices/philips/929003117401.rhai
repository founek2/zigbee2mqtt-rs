// Philips 929003117401 — Hue Perifo ceiling light, 4 spotlights (White)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003117401").

device(#{
    zigbee_model: ["929003117301", "929003117401"],
    model: "929003117401",
    vendor: "Philips",
    description: "Hue Perifo ceiling light, 4 spotlights (White)",
    white_label: [
        #{ vendor: "Philips", model: "929003117301", description: "Hue Perifo Wall Light, 4 spotlights (Black)", fingerprint: [#{ model_id: "929003117301" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
