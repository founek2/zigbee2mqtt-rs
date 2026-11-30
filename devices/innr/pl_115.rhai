// Innr PL 115 — Puck Light
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "PL 115").

device(#{
    zigbee_model: ["PL 115"],
    model: "PL 115",
    vendor: "Innr",
    description: "Puck Light",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
