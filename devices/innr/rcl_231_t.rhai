// Innr RCL 231 T — Round Ceiling Light - Warm to Cool White
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RCL 231 T").

device(#{
    zigbee_model: ["RCL 231 T"],
    model: "RCL 231 T",
    vendor: "Innr",
    description: "Round Ceiling Light - Warm to Cool White",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 500] }, turns_off_at_brightness_1: true }),
    ],
});
