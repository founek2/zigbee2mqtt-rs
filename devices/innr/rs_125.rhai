// Innr RS 125 — GU10 spot
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RS 125").

device(#{
    zigbee_model: ["RS 125"],
    model: "RS 125",
    vendor: "Innr",
    description: "GU10 spot",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
