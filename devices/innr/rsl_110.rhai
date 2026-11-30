// Innr RSL 110 — Recessed spot light
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RSL 110").

device(#{
    zigbee_model: ["RSL 110"],
    model: "RSL 110",
    vendor: "Innr",
    description: "Recessed spot light",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
