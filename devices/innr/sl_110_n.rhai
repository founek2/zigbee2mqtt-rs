// Innr SL 110 N — Spot Flex narrow
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "SL 110 N").

device(#{
    zigbee_model: ["SL 110 N"],
    model: "SL 110 N",
    vendor: "Innr",
    description: "Spot Flex narrow",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
