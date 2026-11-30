// Innr RCL 232 C — Round ceilng light - white and colour
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RCL 232 C").

device(#{
    zigbee_model: ["RCL 232 C"],
    model: "RCL 232 C",
    vendor: "Innr",
    description: "Round ceilng light - white and colour",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 556] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
