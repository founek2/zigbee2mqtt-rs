// Innr RB 175 W — E27 bulb warm dimming
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 175 W").

device(#{
    zigbee_model: ["RB 175 W"],
    model: "RB 175 W",
    vendor: "Innr",
    description: "E27 bulb warm dimming",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
