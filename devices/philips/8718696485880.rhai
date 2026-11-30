// Philips 8718696485880 — Hue white and color ambiance GU10
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8718696485880").

device(#{
    zigbee_model: ["LCT003"],
    model: "8718696485880",
    vendor: "Philips",
    description: "Hue white and color ambiance GU10",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
