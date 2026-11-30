// Philips 9290022944 — Hue white ambiance E14 (with Bluetooth)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290022944").

device(#{
    zigbee_model: ["LTE002"],
    model: "9290022944",
    vendor: "Philips",
    description: "Hue white ambiance E14 (with Bluetooth)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
