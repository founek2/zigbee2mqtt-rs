// Innr SL 110 W — Spot Flex wide
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "SL 110 W").

device(#{
    zigbee_model: ["SL 110 W"],
    model: "SL 110 W",
    vendor: "Innr",
    description: "Spot Flex wide",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
