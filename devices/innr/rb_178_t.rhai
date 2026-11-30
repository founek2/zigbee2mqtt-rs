// Innr RB 178 T — Smart bulb tunable white E27
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 178 T").

device(#{
    zigbee_model: ["RB 178 T"],
    model: "RB 178 T",
    vendor: "Innr",
    description: "Smart bulb tunable white E27",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, turns_off_at_brightness_1: true }),
    ],
});
