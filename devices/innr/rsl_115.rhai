// Innr RSL 115 — Recessed spot light
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RSL 115").

device(#{
    zigbee_model: ["RSL 115"],
    model: "RSL 115",
    vendor: "Innr",
    description: "Recessed spot light",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
