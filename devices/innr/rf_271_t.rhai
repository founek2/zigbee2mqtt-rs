// Innr RF 271 T — Smart E27 filament LED globe light bulb
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RF 271 T").

device(#{
    zigbee_model: ["RF 271 T"],
    model: "RF 271 T",
    vendor: "Innr",
    description: "Smart E27 filament LED globe light bulb",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 556] }, turns_off_at_brightness_1: true }),
    ],
});
