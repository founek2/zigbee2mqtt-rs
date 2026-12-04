// Philips 929003116601 — Hue Perifo gradient light tube large (White)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003116601").

device(#{
    zigbee_model: ["929003116501", "929003116601"],
    model: "929003116601",
    vendor: "Philips",
    description: "Hue Perifo gradient light tube large (White)",
    white_label: [
        #{ vendor: "Philips", model: "929003116501", description: "Hue Perifo gradient light tube large (Black)", fingerprint: [#{ model_id: "929003116501" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
