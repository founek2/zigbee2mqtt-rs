// Innr RB 145 — E14 candle
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 145").

device(#{
    zigbee_model: ["RB 145"],
    model: "RB 145",
    vendor: "Innr",
    description: "E14 candle",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
