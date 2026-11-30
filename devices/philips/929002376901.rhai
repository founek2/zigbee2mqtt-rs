// Philips 929002376901 — Hue Iris white
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002376901").

device(#{
    zigbee_model: ["929002376901"],
    model: "929002376901",
    vendor: "Philips",
    description: "Hue Iris white",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
