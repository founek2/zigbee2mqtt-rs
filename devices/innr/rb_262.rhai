// Innr RB 262 — Smart Bulb White 800lm E27
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 262").

device(#{
    zigbee_model: ["RB 262"],
    model: "RB 262",
    vendor: "Innr",
    description: "Smart Bulb White 800lm E27",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
