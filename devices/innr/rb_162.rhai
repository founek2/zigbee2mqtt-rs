// Innr RB 162 — E27 bulb
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 162").

device(#{
    zigbee_model: ["RB 162"],
    model: "RB 162",
    vendor: "Innr",
    description: "E27 bulb",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
