// Philips 9290022169 — Hue white ambiance E27 with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290022169").

device(#{
    zigbee_model: ["LTA001", "4080130P6", "4300631P6"],
    model: "9290022169",
    vendor: "Philips",
    description: "Hue white ambiance E27 with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
