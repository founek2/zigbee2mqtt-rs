// Innr PL 110 — Puck Light
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "PL 110").

device(#{
    zigbee_model: ["PL 110"],
    model: "PL 110",
    vendor: "Innr",
    description: "Puck Light",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
