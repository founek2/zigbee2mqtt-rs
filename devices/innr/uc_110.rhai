// Innr UC 110 — Under cabinet light
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "UC 110").

device(#{
    zigbee_model: ["UC 110"],
    model: "UC 110",
    vendor: "Innr",
    description: "Under cabinet light",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
