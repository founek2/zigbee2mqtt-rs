// Philips 929003055701 — Hue Devote Ceiling Hanging Light White Ambiance
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003055701").

device(#{
    zigbee_model: ["929003055701"],
    model: "929003055701",
    vendor: "Philips",
    description: "Hue Devote Ceiling Hanging Light White Ambiance",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
