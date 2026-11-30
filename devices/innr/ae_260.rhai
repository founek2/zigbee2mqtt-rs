// Innr AE 260 — E26/24 bulb
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "AE 260").

device(#{
    zigbee_model: ["AE 260"],
    model: "AE 260",
    vendor: "Innr",
    description: "E26/24 bulb",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
