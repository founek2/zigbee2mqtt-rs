// Philips 9290012573A — Hue white and color ambiance E26/E27/E14
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290012573A").

device(#{
    zigbee_model: ["LCT001", "LCT007", "LCT010", "LCT012", "LCT014", "LCT015", "LCT016", "LCT021"],
    model: "9290012573A",
    vendor: "Philips",
    description: "Hue white and color ambiance E26/E27/E14",
    white_label: [
        #{ vendor: "Philips", model: "9290012574", description: "Hue White and Color Ambiance B22/E27 806lm", fingerprint: [#{ model_id: "LCT010" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
