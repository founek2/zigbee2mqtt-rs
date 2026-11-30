// Philips 9290019533 — Hue white ambiance GU10 with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290019533").

device(#{
    zigbee_model: ["929003045001_01", "929003045001_02", "929003045001_03"],
    model: "9290019533",
    vendor: "Philips",
    description: "Hue white ambiance GU10 with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
