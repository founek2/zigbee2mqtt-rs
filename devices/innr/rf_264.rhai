// Innr RF 264 — E27 filament bulb dimmable
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RF 264").

device(#{
    zigbee_model: ["RF 264"],
    model: "RF 264",
    vendor: "Innr",
    description: "E27 filament bulb dimmable",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
