// Namron 3802964 — LED 5,3W CCT E14
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "3802964").

device(#{
    zigbee_model: ["3802964"],
    model: "3802964",
    vendor: "Namron",
    description: "LED 5,3W CCT E14",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
