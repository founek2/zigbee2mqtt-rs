// Philips 8718696166079 — Hue Tuar outdoor wall light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8718696166079").

device(#{
    zigbee_model: ["1740447P0"],
    model: "8718696166079",
    vendor: "Philips",
    description: "Hue Tuar outdoor wall light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
