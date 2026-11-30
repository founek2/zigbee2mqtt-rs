// Innr RB 265 — E27 bulb
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 265").

device(#{
    zigbee_model: ["RB 265"],
    model: "RB 265",
    vendor: "Innr",
    description: "E27 bulb",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
