// Philips 9290018187B — Hue white and color ambiance LightStrip outdoor
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290018187B").

device(#{
    zigbee_model: ["LST003", "LST004"],
    model: "9290018187B",
    vendor: "Philips",
    description: "Hue white and color ambiance LightStrip outdoor",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
