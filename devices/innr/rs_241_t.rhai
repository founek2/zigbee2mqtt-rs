// Innr RS 241 T — GU10 spot 420 lm, dimmable, white spectrum
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RS 241 T").

device(#{
    zigbee_model: ["RS 241 T"],
    model: "RS 241 T",
    vendor: "Innr",
    description: "GU10 spot 420 lm, dimmable, white spectrum",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 455] }, turns_off_at_brightness_1: true }),
    ],
});
