// Philips 8719514338142 — Hue White ambiance Runner double spotlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514338142").

device(#{
    zigbee_model: ["929003045601_01", "929003045601_02"],
    model: "8719514338142",
    vendor: "Philips",
    description: "Hue White ambiance Runner double spotlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
