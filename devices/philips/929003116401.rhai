// Philips 929003116401 — Hue Perifo gradient light tube small (White)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003116401").

device(#{
    zigbee_model: ["929003116301", "929003116401"],
    model: "929003116401",
    vendor: "Philips",
    description: "Hue Perifo gradient light tube small (White)",
    white_label: [
        #{ vendor: "Philips", model: "929003116301", description: "Hue Perifo gradient light tube small (Black)", fingerprint: [#{ model_id: "929003116301" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
