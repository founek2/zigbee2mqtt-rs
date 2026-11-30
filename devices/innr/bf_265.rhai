// Innr BF 265 — B22 bulb filament clear
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "BF 265").

device(#{
    zigbee_model: ["BF 265"],
    model: "BF 265",
    vendor: "Innr",
    description: "B22 bulb filament clear",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
