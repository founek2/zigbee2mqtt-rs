// Philips 1743230P7 — Hue outdoor Impress lantern
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "1743230P7").

device(#{
    zigbee_model: ["1743230P7"],
    model: "1743230P7",
    vendor: "Philips",
    description: "Hue outdoor Impress lantern",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
