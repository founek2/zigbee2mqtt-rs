// Philips 9290024782 — Hue G125 B22 White Ambiance filament bulb
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290024782").

device(#{
    zigbee_model: ["LTO003"],
    model: "9290024782",
    vendor: "Philips",
    description: "Hue G125 B22 White Ambiance filament bulb",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
