// Philips 929004611201 — Hue Xamento White and Color Ambiance Spot (White)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004611201").

device(#{
    zigbee_model: ["929004611201", "929003812601", "929003812801"],
    model: "929004611201",
    vendor: "Philips",
    description: "Hue Xamento White and Color Ambiance Spot (White)",
    white_label: [
        #{ vendor: "Philips", model: "929003812601", description: "Hue Xamento White and Color Ambiance Spot (Black)", fingerprint: [#{ model_id: "929003812601" }] },
        #{ vendor: "Philips", model: "929003812801", description: "Hue Xamento White and Color Ambiance Spot (Silver)", fingerprint: [#{ model_id: "929003812801" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
