// Philips 5063431P7 — Hue Bluetooth White & Color Ambiance spot Fugato white (4 spots)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5063431P7").

device(#{
    zigbee_model: ["5063431P7"],
    model: "5063431P7",
    vendor: "Philips",
    description: "Hue Bluetooth White & Color Ambiance spot Fugato white (4 spots)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
