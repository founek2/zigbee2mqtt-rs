// Innr OLS 210 — Smart outdoor light string
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "OLS 210").

device(#{
    zigbee_model: ["OLS 210"],
    model: "OLS 210",
    vendor: "Innr",
    description: "Smart outdoor light string",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
