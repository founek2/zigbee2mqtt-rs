// Philips 9290031508 — Hue White and Color Ambiance PAR38 outdoor spotlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290031508").

device(#{
    zigbee_model: ["LCS002"],
    model: "9290031508",
    vendor: "Philips",
    description: "Hue White and Color Ambiance PAR38 outdoor spotlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
