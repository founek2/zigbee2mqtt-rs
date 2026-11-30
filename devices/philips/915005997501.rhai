// Philips 915005997501 — Hue Bluetooth white & color ambiance ceiling lamp Infuse large
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005997501").

device(#{
    zigbee_model: ["915005997501", "915005997401", "929003542401"],
    model: "915005997501",
    vendor: "Philips",
    description: "Hue Bluetooth white & color ambiance ceiling lamp Infuse large",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
