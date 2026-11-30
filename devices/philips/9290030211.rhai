// Philips 9290030211 — Hue white Candle bulb E14 bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290030211").

device(#{
    zigbee_model: ["LWE007"],
    model: "9290030211",
    vendor: "Philips",
    description: "Hue white Candle bulb E14 bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
