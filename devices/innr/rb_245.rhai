// Innr RB 245 — E14 candle
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 245").

device(#{
    zigbee_model: ["RB 245"],
    model: "RB 245",
    vendor: "Innr",
    description: "E14 candle",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
