// Philips 915005106701 — Hue white and color ambiance LightStrip plus
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005106701").

device(#{
    zigbee_model: ["LST002"],
    model: "915005106701",
    vendor: "Philips",
    description: "Hue white and color ambiance LightStrip plus",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
