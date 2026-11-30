// Innr DL 110 W — Spot wide
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "DL 110 W").

device(#{
    zigbee_model: ["DL 110 W"],
    model: "DL 110 W",
    vendor: "Innr",
    description: "Spot wide",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
