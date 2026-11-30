// Philips 9290038551 — Hue white ambiance A19 810lm with Bluetooth E26
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290038551").

device(#{
    zigbee_model: ["LTA017"],
    model: "9290038551",
    vendor: "Philips",
    description: "Hue white ambiance A19 810lm with Bluetooth E26",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
