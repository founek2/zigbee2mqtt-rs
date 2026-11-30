// Innr RB 243 — E14 candle
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 243").

device(#{
    zigbee_model: ["RB 243"],
    model: "RB 243",
    vendor: "Innr",
    description: "E14 candle",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
