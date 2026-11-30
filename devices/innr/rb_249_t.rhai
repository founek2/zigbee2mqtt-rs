// Innr RB 249 T — E14 candle, dimmable with, color temp
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 249 T").

device(#{
    zigbee_model: ["RB 249 T"],
    model: "RB 249 T",
    vendor: "Innr",
    description: "E14 candle, dimmable with, color temp",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [200, 454] }, turns_off_at_brightness_1: true }),
    ],
});
