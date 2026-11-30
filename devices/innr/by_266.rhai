// Innr BY 266 — B22 (Bayonet) bulb, dimmable
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "BY 266").

device(#{
    zigbee_model: ["BY 266"],
    model: "BY 266",
    vendor: "Innr",
    description: "B22 (Bayonet) bulb, dimmable",
    ota: true,
    endpoints: #{ "default": 1 },

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
