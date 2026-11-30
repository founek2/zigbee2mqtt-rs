// Innr RCL 241 T — Round Ceiling Light (42cm)- Warm to Cool White
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RCL 241 T").

device(#{
    zigbee_model: ["RCL 241 T"],
    model: "RCL 241 T",
    vendor: "Innr",
    description: "Round Ceiling Light (42cm)- Warm to Cool White",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 500] }, turns_off_at_brightness_1: true }),
    ],
});
