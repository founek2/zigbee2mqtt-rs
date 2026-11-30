// Philips 7099860PH — LivingColors Aura
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "7099860PH").

device(#{
    zigbee_model: ["LLC014"],
    model: "7099860PH",
    vendor: "Philips",
    description: "LivingColors Aura",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
