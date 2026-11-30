// Philips 9290030521 — Hue white G125 B22 LED bulb filament giant globe
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290030521").

device(#{
    zigbee_model: ["LWO007"],
    model: "9290030521",
    vendor: "Philips",
    description: "Hue white G125 B22 LED bulb filament giant globe",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
