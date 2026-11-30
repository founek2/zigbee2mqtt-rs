// Innr RB 267 — E27 smart bulb white 1100
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 267").

device(#{
    zigbee_model: ["RB 267"],
    model: "RB 267",
    vendor: "Innr",
    description: "E27 smart bulb white 1100",
    ota: true,
    endpoints: #{ "default": 1 },

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
