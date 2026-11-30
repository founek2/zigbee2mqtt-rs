// Philips 9290023351B — Hue white A21 bulb E26 with Bluetooth (1600 Lumen)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290023351B").

device(#{
    zigbee_model: ["LWA030"],
    model: "9290023351B",
    vendor: "Philips",
    description: "Hue white A21 bulb E26 with Bluetooth (1600 Lumen)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
