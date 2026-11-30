// Innr RB 165 — E27 bulb
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 165").

device(#{
    zigbee_model: ["RB 165"],
    model: "RB 165",
    vendor: "Innr",
    description: "E27 bulb",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
