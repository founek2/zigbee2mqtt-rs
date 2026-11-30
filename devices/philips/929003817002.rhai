// Philips 929003817002 — Philips Hue solo lightstrip (5 meters / 16 feet)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003817002").

device(#{
    zigbee_model: ["LCL009", "LCL010"],
    model: "929003817002",
    vendor: "Philips",
    description: "Philips Hue solo lightstrip (5 meters / 16 feet)",
    white_label: [
        #{ vendor: "Philips", model: "929003817101", description: "Philips Hue solo lightstrip (10 meters / 33 feet)", fingerprint: [#{ model_id: "LCL010" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
