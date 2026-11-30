// Philips 8719514343320 — Hue white A67 bulb E26 with Bluetooth (1600 Lumen)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514343320").

device(#{
    zigbee_model: ["LWA031"],
    model: "8719514343320",
    vendor: "Philips",
    description: "Hue white A67 bulb E26 with Bluetooth (1600 Lumen)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
