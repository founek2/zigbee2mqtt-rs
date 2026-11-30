// Innr RS 227 T — GU10 spot 420 lm, dimmable, white spectrum
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RS 227 T").

device(#{
    zigbee_model: ["RS 227 T"],
    model: "RS 227 T",
    vendor: "Innr",
    description: "GU10 spot 420 lm, dimmable, white spectrum",
    ota: true,
    endpoints: #{ "default": 1 },

    extend: [
        light(#{ color_temp: #{ range: [200, 454] }, turns_off_at_brightness_1: true }),
    ],
});
