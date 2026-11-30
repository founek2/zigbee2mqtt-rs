// Innr BE 220 — E26/E24 white bulb
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "BE 220").

device(#{
    zigbee_model: ["BE 220"],
    model: "BE 220",
    vendor: "Innr",
    description: "E26/E24 white bulb",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
