// Philips 9290031452 — Hue white ambiance filament E14 (with Bluetooth)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290031452").

device(#{
    zigbee_model: ["LTE005"],
    model: "9290031452",
    vendor: "Philips",
    description: "Hue white ambiance filament E14 (with Bluetooth)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [222, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
