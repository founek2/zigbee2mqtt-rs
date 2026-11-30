// Philips 929002294102 — Hue white candle bulb E14 bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002294102").

device(#{
    zigbee_model: ["LWE006"],
    model: "929002294102",
    vendor: "Philips",
    description: "Hue white candle bulb E14 bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
