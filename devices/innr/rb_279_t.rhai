// Innr RB 279 T — Smart bulb tunable white E27
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 279 T").

device(#{
    zigbee_model: ["RB 279 T"],
    model: "RB 279 T",
    vendor: "Innr",
    description: "Smart bulb tunable white E27",
    ota: true,
    endpoints: #{ "default": 1 },

    extend: [
        light(#{ color_temp: #{ range: [200, 454] }, turns_off_at_brightness_1: true }),
    ],
});
