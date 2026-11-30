// Innr RS 229 T — GU10 spot 350 lm, dimmable, white spectrum
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RS 229 T").

device(#{
    zigbee_model: ["RS 229 T"],
    model: "RS 229 T",
    vendor: "Innr",
    description: "GU10 spot 350 lm, dimmable, white spectrum",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [200, 454] }, color: #{ apply_red_fix: true }, turns_off_at_brightness_1: true }),
    ],
});
