// Innr BF 263 — B22 filament bulb dimmable
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "BF 263").

device(#{
    zigbee_model: ["BF 263"],
    model: "BF 263",
    vendor: "Innr",
    description: "B22 filament bulb dimmable",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
