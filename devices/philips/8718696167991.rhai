// Philips 8718696167991 — Hue Calla outdoor
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8718696167991").

device(#{
    zigbee_model: ["LCF002", "LCF001"],
    model: "8718696167991",
    vendor: "Philips",
    description: "Hue Calla outdoor",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
