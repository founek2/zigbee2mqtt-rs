// Innr BB 262 — Smart Bulb White 800lm B22
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "BB 262").

device(#{
    zigbee_model: ["BB 262"],
    model: "BB 262",
    vendor: "Innr",
    description: "Smart Bulb White 800lm B22",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
