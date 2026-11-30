// Gledopto GL-C-009S — Zigbee LED Controller W (plus)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-C-009S").

device(#{
    zigbee_model: ["GL-C-009S"],
    model: "GL-C-009S",
    vendor: "Gledopto",
    description: "Zigbee LED Controller W (plus)",

    extend: [
        gledopto_light(#{ power_on_behavior: false }),
    ],
});
