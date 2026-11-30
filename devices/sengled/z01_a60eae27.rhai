// Sengled Z01-A60EAE27 — Element Plus (A60)
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "Z01-A60EAE27").

device(#{
    zigbee_model: ["Z01-A60EAE27"],
    model: "Z01-A60EAE27",
    vendor: "Sengled",
    description: "Element Plus (A60)",
    ota: true,

    extend: [
        light(#{ effect: false, power_on_behavior: false, color_temp: #{  } }),
    ],
});
