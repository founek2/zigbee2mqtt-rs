// Innr BY 165 — B22 bulb dimmable
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "BY 165").

device(#{
    zigbee_model: ["BY 165", "BY 265"],
    model: "BY 165",
    vendor: "Innr",
    description: "B22 bulb dimmable",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
