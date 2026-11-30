// Innr RB 266 — E27 bulb
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 266").

device(#{
    zigbee_model: ["RB 266"],
    model: "RB 266",
    vendor: "Innr",
    description: "E27 bulb",
    ota: true,
    endpoints: #{ "default": 1 },

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
