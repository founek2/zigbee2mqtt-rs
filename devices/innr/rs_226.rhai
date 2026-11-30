// Innr RS 226 — GU10 Spot
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RS 226").

device(#{
    zigbee_model: ["RS 226"],
    model: "RS 226",
    vendor: "Innr",
    description: "GU10 Spot",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
