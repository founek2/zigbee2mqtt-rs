// Innr RS 240 — Smart spot white GU10 
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RS 240").

device(#{
    zigbee_model: ["RS 240"],
    model: "RS 240",
    vendor: "Innr",
    description: "Smart spot white GU10 ",
    ota: true,

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
