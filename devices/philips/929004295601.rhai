// Philips 929004295601 — Hue white ambiance B39 Candle E14
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004295601").

device(#{
    zigbee_model: ["LTE009"],
    model: "929004295601",
    vendor: "Philips",
    description: "Hue white ambiance B39 Candle E14",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
