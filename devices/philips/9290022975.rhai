// Philips 9290022975 — Hue White Ambiance E17 40W 470 lumen
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290022975").

device(#{
    zigbee_model: ["LTE003"],
    model: "9290022975",
    vendor: "Philips",
    description: "Hue White Ambiance E17 40W 470 lumen",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
