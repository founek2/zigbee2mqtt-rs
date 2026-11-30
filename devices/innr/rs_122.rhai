// Innr RS 122 — GU10 spot
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RS 122").

device(#{
    zigbee_model: ["RS 122"],
    model: "RS 122",
    vendor: "Innr",
    description: "GU10 spot",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
