// Innr RF 265 — E27 bulb filament clear
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RF 265").

device(#{
    zigbee_model: ["RF 265"],
    model: "RF 265",
    vendor: "Innr",
    description: "E27 bulb filament clear",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
