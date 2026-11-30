// Innr RF 273 T — Smart E27 filament LED light bulb
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RF 273 T").

device(#{
    zigbee_model: ["RF 273 T"],
    model: "RF 273 T",
    vendor: "Innr",
    description: "Smart E27 filament LED light bulb",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 556] }, turns_off_at_brightness_1: true }),
    ],
});
