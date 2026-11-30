// Philips 1746430P7 — Hue outdoor Resonate wall lamp (black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "1746430P7").

device(#{
    zigbee_model: ["1746430P7", "929003098701"],
    model: "1746430P7",
    vendor: "Philips",
    description: "Hue outdoor Resonate wall lamp (black)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
