// Innr RS 228 T — GU10 spot 350 lm, dimmable, white spectrum
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RS 228 T").

device(#{
    zigbee_model: ["RS 228 T"],
    model: "RS 228 T",
    vendor: "Innr",
    description: "GU10 spot 350 lm, dimmable, white spectrum",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [200, 454] }, color: #{ apply_red_fix: true }, turns_off_at_brightness_1: true }),
    ],
});
