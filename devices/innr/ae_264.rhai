// Innr AE 264 — Smart E26 LED bulb
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "AE 264").

device(#{
    zigbee_model: ["AE 264"],
    model: "AE 264",
    vendor: "Innr",
    description: "Smart E26 LED bulb",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
