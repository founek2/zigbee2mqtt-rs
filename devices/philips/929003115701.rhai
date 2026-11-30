// Philips 929003115701 — Hue Perifo cylinder spotlight (Black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003115701").

device(#{
    zigbee_model: ["929003115701", "929003115801", "929003617901"],
    model: "929003115701",
    vendor: "Philips",
    description: "Hue Perifo cylinder spotlight (Black)",
    white_label: [
        #{ vendor: "Philips", model: "929003115801", description: "Hue Perifo cylinder spotlight (White)", fingerprint: [#{ model_id: "929003115801" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
