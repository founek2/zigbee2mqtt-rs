// Innr AE 270 T-2 — E26/24 bulb 1100lm, dimmable, white spectrum
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "AE 270 T-2").

device(#{
    zigbee_model: ["AE 270 T-2"],
    model: "AE 270 T-2",
    vendor: "Innr",
    description: "E26/24 bulb 1100lm, dimmable, white spectrum",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [154, 500] }, turns_off_at_brightness_1: true }),
    ],
});
