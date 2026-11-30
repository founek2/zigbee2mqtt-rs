// Innr RS 128 T — GU10 spot 350 lm, dimmable, white spectrum
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RS 128 T").

device(#{
    zigbee_model: ["RS 128 T"],
    model: "RS 128 T",
    vendor: "Innr",
    description: "GU10 spot 350 lm, dimmable, white spectrum",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, turns_off_at_brightness_1: true }),
    ],
});
