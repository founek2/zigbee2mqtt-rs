// Philips 3115331PH — Phoenix light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3115331PH").

device(#{
    zigbee_model: ["HML004"],
    model: "3115331PH",
    vendor: "Philips",
    description: "Phoenix light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
