// Innr AE 262 — Smart E26 LED bulb
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "AE 262").

device(#{
    zigbee_model: ["AE 262"],
    model: "AE 262",
    vendor: "Innr",
    description: "Smart E26 LED bulb",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
