// Innr DL 110 N — Spot narrow
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "DL 110 N").

device(#{
    zigbee_model: ["DL 110 N"],
    model: "DL 110 N",
    vendor: "Innr",
    description: "Spot narrow",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
