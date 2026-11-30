// Philips 929002980901 — Hue white ambiance G40 E26 filament globe with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002980901").

device(#{
    zigbee_model: ["LTO005", "929002980901"],
    model: "929002980901",
    vendor: "Philips",
    description: "Hue white ambiance G40 E26 filament globe with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [222, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
