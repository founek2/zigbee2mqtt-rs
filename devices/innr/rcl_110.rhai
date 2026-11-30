// Innr RCL 110 — Round ceiling light
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RCL 110").

device(#{
    zigbee_model: ["RCL 110"],
    model: "RCL 110",
    vendor: "Innr",
    description: "Round ceiling light",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
