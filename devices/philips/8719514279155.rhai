// Philips 8719514279155 — Hue white G125 B22 LED bulb filament giant globe
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514279155").

device(#{
    zigbee_model: ["LWO004"],
    model: "8719514279155",
    vendor: "Philips",
    description: "Hue white G125 B22 LED bulb filament giant globe",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
