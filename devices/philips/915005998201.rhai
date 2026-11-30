// Philips 915005998201 — Hue Bluetooth white & color ambiance ceiling lamp Infuse
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005998201").

device(#{
    zigbee_model: ["915005998201"],
    model: "915005998201",
    vendor: "Philips",
    description: "Hue Bluetooth white & color ambiance ceiling lamp Infuse",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
