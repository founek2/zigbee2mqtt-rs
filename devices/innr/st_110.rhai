// Innr ST 110 — Strip Light
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "ST 110").

device(#{
    zigbee_model: ["ST 110"],
    model: "ST 110",
    vendor: "Innr",
    description: "Strip Light",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
