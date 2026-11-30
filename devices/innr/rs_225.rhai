// Innr RS 225 — GU10 Spot
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RS 225").

device(#{
    zigbee_model: ["RS 225"],
    model: "RS 225",
    vendor: "Innr",
    description: "GU10 Spot",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
