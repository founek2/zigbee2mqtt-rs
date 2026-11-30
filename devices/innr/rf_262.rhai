// Innr RF 262 — E27 smart filament LED light bulb
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RF 262").

device(#{
    zigbee_model: ["RF 262"],
    model: "RF 262",
    vendor: "Innr",
    description: "E27 smart filament LED light bulb",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
