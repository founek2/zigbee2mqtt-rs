// Philips 7299355PH — Hue white and color ambiance LightStrip
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "7299355PH").

device(#{
    zigbee_model: ["LST001"],
    model: "7299355PH",
    vendor: "Philips",
    description: "Hue white and color ambiance LightStrip",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
