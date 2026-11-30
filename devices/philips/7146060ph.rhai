// Philips 7146060PH — Hue Go
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "7146060PH").

device(#{
    zigbee_model: ["LLC020"],
    model: "7146060PH",
    vendor: "Philips",
    description: "Hue Go",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
