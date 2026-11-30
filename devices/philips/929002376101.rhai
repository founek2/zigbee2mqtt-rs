// Philips 929002376101 — Hue Iris generation 3/4 (white)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002376101").

device(#{
    zigbee_model: ["929002376101"],
    model: "929002376101",
    vendor: "Philips",
    description: "Hue Iris generation 3/4 (white)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
