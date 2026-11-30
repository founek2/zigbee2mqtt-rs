// Namron 3802961 — LED 9W CCT E27
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "3802961").

device(#{
    zigbee_model: ["3802961"],
    model: "3802961",
    vendor: "Namron",
    description: "LED 9W CCT E27",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
