// Philips 433714 — Hue Lux A19 bulb E27
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "433714").

device(#{
    zigbee_model: ["LWB004"],
    model: "433714",
    vendor: "Philips",
    description: "Hue Lux A19 bulb E27",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
