// Innr SL 110 M — Spot Flex medium
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "SL 110 M").

device(#{
    zigbee_model: ["SL 110 M"],
    model: "SL 110 M",
    vendor: "Innr",
    description: "Spot Flex medium",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
