// Innr AE 270 T — E26/24 bulb 1100lm, dimmable, white spectrum
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "AE 270 T").

device(#{
    zigbee_model: ["AE 270 T"],
    model: "AE 270 T",
    vendor: "Innr",
    description: "E26/24 bulb 1100lm, dimmable, white spectrum",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [154, 500] }, turns_off_at_brightness_1: true }),
    ],
});
