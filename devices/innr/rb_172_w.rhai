// Innr RB 172 W — Zigbee E27 retrofit bulb, warm dimmable 2200-2700K, 806 Lm
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 172 W").

device(#{
    zigbee_model: ["RB 172 W"],
    model: "RB 172 W",
    vendor: "Innr",
    description: "Zigbee E27 retrofit bulb, warm dimmable 2200-2700K, 806 Lm",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
