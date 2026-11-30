// Philips 929003116101 — Hue Perifo linear light bar (Black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003116101").

device(#{
    zigbee_model: ["929003116101", "929003116201", "929003618201"],
    model: "929003116101",
    vendor: "Philips",
    description: "Hue Perifo linear light bar (Black)",
    white_label: [
        #{ vendor: "Philips", model: "929003116201", description: "Hue Perifo linear light bar (White)", fingerprint: [#{ model_id: "929003116201" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
