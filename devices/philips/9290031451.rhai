// Philips 9290031451 — Hue white ambiance filament E12 with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290031451").

device(#{
    zigbee_model: ["LTE004"],
    model: "9290031451",
    vendor: "Philips",
    description: "Hue white ambiance filament E12 with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
