// Philips 929003116001 — Hue Perifo cylinder pendant (White)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003116001").

device(#{
    zigbee_model: ["929003116001", "929003115901"],
    model: "929003116001",
    vendor: "Philips",
    description: "Hue Perifo cylinder pendant (White)",
    white_label: [
        #{ vendor: "Philips", model: "929003115901", description: "Hue Perifo cylinder pendant (Black)", fingerprint: [#{ model_id: "929003115901" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
