// Philips 929003809401 — Hue White and Color Ambiance GU10 (Centura - Black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003809401").

device(#{
    zigbee_model: ["929003809201", "929003809401"],
    model: "929003809401",
    vendor: "Philips",
    description: "Hue White and Color Ambiance GU10 (Centura - Black)",
    white_label: [
        #{ vendor: "Philips", model: "929003809201", description: "Hue White and Color Ambiance GU10 (Centura - Silver)", fingerprint: [#{ model_id: "929003809201" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
