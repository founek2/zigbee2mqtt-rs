// Innr RB 246 T — E14 mini bulb, dimmable with, color temp
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 246 T").

device(#{
    zigbee_model: ["RB 246 T"],
    model: "RB 246 T",
    vendor: "Innr",
    description: "E14 mini bulb, dimmable with, color temp",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 500] }, turns_off_at_brightness_1: true }),
    ],
});
