// Innr RF 261 — E27 filament bulb dimmable
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RF 261").

device(#{
    zigbee_model: ["RF 261"],
    model: "RF 261",
    vendor: "Innr",
    description: "E27 filament bulb dimmable",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
