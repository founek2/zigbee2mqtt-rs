// Philips 929003531702 — Hue Bluetooth white & color ambiance ceiling lamp Infuse medium
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003531702").

device(#{
    zigbee_model: ["929003531702"],
    model: "929003531702",
    vendor: "Philips",
    description: "Hue Bluetooth white & color ambiance ceiling lamp Infuse medium",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
