// Innr RCL 242 C — Round ceilng light (42cm) - white and colour
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RCL 242 C").

device(#{
    zigbee_model: ["RCL 242 C"],
    model: "RCL 242 C",
    vendor: "Innr",
    description: "Round ceilng light (42cm) - white and colour",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 556] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
