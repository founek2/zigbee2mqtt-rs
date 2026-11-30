// Innr RB 248 T — E14 candle with white spectrum
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 248 T").

device(#{
    zigbee_model: ["RB 248 T"],
    model: "RB 248 T",
    vendor: "Innr",
    description: "E14 candle with white spectrum",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: #{ apply_red_fix: true }, turns_off_at_brightness_1: true }),
    ],
});
