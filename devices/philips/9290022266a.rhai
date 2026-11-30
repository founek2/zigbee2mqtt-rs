// Philips 9290022266A — Hue White and color ambiance A19 800 lumen
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290022266A").

device(#{
    zigbee_model: ["LCA005"],
    model: "9290022266A",
    vendor: "Philips",
    description: "Hue White and color ambiance A19 800 lumen",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
