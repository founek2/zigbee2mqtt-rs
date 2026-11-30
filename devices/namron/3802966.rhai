// Namron 3802966 — LED 4.8W CCT GU10
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "3802966").

device(#{
    zigbee_model: ["3802966"],
    model: "3802966",
    vendor: "Namron",
    description: "LED 4.8W CCT GU10",

    extend: [
        light(#{ color_temp: #{ range: [153, 454] } }),
    ],
});
